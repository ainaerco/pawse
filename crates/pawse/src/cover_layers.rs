use std::io::{Cursor, Read};
use std::sync::Arc;

use gpui::RenderImage;
use image::RgbaImage;
use image::imageops::{FilterType, resize};

use crate::cover_tilt;

const MAX_LAYERS: usize = 8;
/// Of all the layer files together: the web remote sends them in one answer.
const MAX_BYTES: u64 = 32 * 1024 * 1024;
/// Of all the layers together, 256 MB once decoded.
const MAX_PIXELS: u64 = 64 * 1024 * 1024;
/// Longest side of the picture shown at rest.
const MAX_FLAT_SIDE: u32 = 2048;
/// A layer whose every pixel is at least this opaque can be the back.
const OPAQUE: u8 = 250;

const END_OF_ARCHIVE: &[u8] = b"PK\x05\x06";
/// The end record and the longest comment that can follow it.
const END_OF_ARCHIVE_REACH: usize = 22 + u16::MAX as usize;

/// The pictures of a layered cover, front first: one size, BGRA with premultiplied alpha.
pub struct CoverLayers {
    pub images: Vec<RgbaImage>,
}

pub struct LayeredCover {
    /// The layers stacked as they lie at rest.
    pub flat: Arc<RenderImage>,
    pub aspect: f32,
    pub layers: Arc<CoverLayers>,
}

/// Whether a zip follows the picture in `bytes`. Cheap: only the end is looked at.
pub fn holds_archive(bytes: &[u8]) -> bool {
    let tail = &bytes[bytes.len().saturating_sub(END_OF_ARCHIVE_REACH)..];
    tail.windows(END_OF_ARCHIVE.len())
        .any(|window| window == END_OF_ARCHIVE)
}

/// The layers zipped onto the end of a cover picture; `None` for a plain picture, and,
/// logged, for an archive that is not a set of layers.
pub fn decode(bytes: &[u8]) -> Option<LayeredCover> {
    if !holds_archive(bytes) {
        return None;
    }
    unpack(bytes)
        .and_then(stack)
        .inspect_err(|e| log::warn!("cover layers: {e:#}"))
        .ok()
}

fn is_layer_name(path: &str) -> bool {
    let name = file_name(path);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    !path.starts_with("__MACOSX/")
        && !name.starts_with('.')
        && extension.is_some_and(|extension| {
            ["png", "webp", "jpg", "jpeg", "gif", "bmp"]
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Orders `layer2` before `layer10`.
fn natural_key(path: &str) -> Vec<(String, u64)> {
    file_name(path)
        .to_lowercase()
        .split_inclusive(|c: char| !c.is_ascii_digit())
        .map(|part| {
            let digits = part.trim_end_matches(|c: char| !c.is_ascii_digit());
            (
                part[digits.len()..].to_string(),
                digits.parse().unwrap_or(0),
            )
        })
        .collect()
}

/// The layers' own files, front first, with their content types; empty for a plain picture.
pub fn files(bytes: &[u8]) -> Vec<(Vec<u8>, &'static str)> {
    if !holds_archive(bytes) {
        return Vec::new();
    }
    unpack(bytes)
        .inspect_err(|e| log::warn!("cover layers: {e:#}"))
        .unwrap_or_default()
        .into_iter()
        .map(|layer| (layer.file, layer.content_type))
        .collect()
}

struct Layer {
    file: Vec<u8>,
    content_type: &'static str,
    image: RgbaImage,
}

fn image_reader(file: &[u8]) -> std::io::Result<image::ImageReader<Cursor<&[u8]>>> {
    image::ImageReader::new(Cursor::new(file)).with_guessed_format()
}

/// The pictures of the archive, front first. Nothing is decoded before the limits are
/// checked.
fn unpack(bytes: &[u8]) -> anyhow::Result<Vec<Layer>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut names: Vec<String> = archive
        .file_names()
        .filter_map(Result::ok)
        .filter(|name| is_layer_name(name))
        .map(|name| name.into_owned())
        .collect();
    anyhow::ensure!(
        (2..=MAX_LAYERS).contains(&names.len()),
        "{} pictures in the archive, 2 to {MAX_LAYERS} expected",
        names.len()
    );
    names.sort_by_cached_key(|name| natural_key(name));
    let mut files = Vec::with_capacity(names.len());
    let mut bytes_left = MAX_BYTES;
    let mut pixels = 0;
    for name in &names {
        let mut file = Vec::new();
        archive
            .by_name(name)?
            .take(bytes_left + 1)
            .read_to_end(&mut file)?;
        bytes_left = bytes_left
            .checked_sub(file.len() as u64)
            .ok_or_else(|| anyhow::anyhow!("the layers take over {MAX_BYTES} bytes"))?;
        let (w, h) = image_reader(&file)?.into_dimensions()?;
        pixels += u64::from(w) * u64::from(h);
        anyhow::ensure!(
            pixels <= MAX_PIXELS,
            "the layers have over {MAX_PIXELS} pixels"
        );
        files.push(file);
    }
    let layers = files
        .into_iter()
        .map(|file| {
            let reader = image_reader(&file)?;
            let content_type = reader
                .format()
                .map_or("image/png", |format| format.to_mime_type());
            let image = reader.decode()?.into_rgba8();
            Ok(Layer {
                file,
                content_type,
                image,
            })
        })
        .collect::<anyhow::Result<_>>()?;
    Ok(front_first(layers))
}

fn is_opaque(image: &RgbaImage) -> bool {
    image.pixels().all(|pixel| pixel[3] >= OPAQUE)
}

/// The lowest number is the front, unless only that one could be the back.
fn front_first(mut layers: Vec<Layer>) -> Vec<Layer> {
    if let [first, .., last] = layers.as_slice()
        && is_opaque(&first.image)
        && !is_opaque(&last.image)
    {
        layers.reverse();
    }
    layers
}

fn stack(layers: Vec<Layer>) -> anyhow::Result<LayeredCover> {
    let mut images: Vec<RgbaImage> = layers.into_iter().map(|layer| layer.image).collect();
    let (w, h) = images[0].dimensions();
    anyhow::ensure!(w > 0 && h > 0, "an empty picture");
    let flat_size = fitted(w, h, MAX_FLAT_SIDE);
    for image in &mut images {
        let bgra = image.as_chunks_mut::<4>().0;
        bgra.iter_mut().for_each(|pixel| pixel.swap(0, 2));
        premultiply(image);
        if image.dimensions() != flat_size {
            *image = resize(image, flat_size.0, flat_size.1, FilterType::Triangle);
        }
    }
    let flat = RenderImage::new(vec![image::Frame::new(flatten(&images))]);

    let (w, h) = flat_size;
    let kept = fitted(w, h, cover_tilt::MAX_SIDE as u32);
    if kept != flat_size {
        for image in &mut images {
            *image = resize(image, kept.0, kept.1, FilterType::Triangle);
        }
    }
    Ok(LayeredCover {
        flat: Arc::new(flat),
        aspect: w as f32 / h as f32,
        layers: Arc::new(CoverLayers { images }),
    })
}

fn fitted(w: u32, h: u32, max_side: u32) -> (u32, u32) {
    let scale = (max_side as f32 / w.max(h) as f32).min(1.);
    let side = |length: u32| ((length as f32 * scale).round() as u32).max(1);
    (side(w), side(h))
}

pub fn premultiply(image: &mut RgbaImage) {
    for pixel in image.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

/// Layers of one size, front first, as one picture with straight alpha.
fn flatten(layers: &[RgbaImage]) -> RgbaImage {
    let (w, h) = layers[0].dimensions();
    let mut flat = RgbaImage::new(w, h);
    for (i, out) in flat.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let mut color = [0_f32; 4];
        for layer in layers {
            let room = 1. - color[3] / 255.;
            for (sum, channel) in color.iter_mut().zip(&layer.as_raw()[i * 4..][..4]) {
                *sum += f32::from(*channel) * room;
            }
            if color[3] >= 254.5 {
                break;
            }
        }
        let alpha = color[3];
        if alpha > 0. {
            let straight = 255. / alpha;
            *out = [
                (color[0] * straight + 0.5) as u8,
                (color[1] * straight + 0.5) as u8,
                (color[2] * straight + 0.5) as u8,
                (alpha + 0.5) as u8,
            ];
        }
    }
    flat
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use image::Rgba;
    use rstest::rstest;

    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    fn png(image: &RgbaImage) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn filled(color: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(8, 8, Rgba(color))
    }

    /// Red on its left half, clear on the right.
    fn cutout() -> RgbaImage {
        RgbaImage::from_fn(8, 8, |x, _| Rgba(if x < 4 { RED } else { [0; 4] }))
    }

    fn zipped(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn packed(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        [png(&filled([9, 9, 9, 255])), zipped(files)].concat()
    }

    #[test]
    fn a_plain_picture_has_no_layers() {
        let plain = png(&filled(RED));
        assert!(!holds_archive(&plain));
        assert!(decode(&plain).is_none());
        assert!(files(&plain).is_empty());
    }

    #[rstest]
    #[case::lowest_number_in_front("layer1.png", "layer10.png")]
    #[case::opaque_first_means_back_first("1.png", "0.png")]
    fn the_cutout_lies_over_the_background(#[case] cutout_name: &str, #[case] back_name: &str) {
        let bytes = packed(&[
            (back_name, png(&filled(BLUE))),
            (cutout_name, png(&cutout())),
            ("__MACOSX/._layer1.png", b"junk".to_vec()),
            ("notes.txt", b"notes".to_vec()),
        ]);
        let cover = decode(&bytes).unwrap();
        assert_eq!(cover.aspect, 1.);
        assert_eq!(cover.layers.images.len(), 2);
        assert_eq!(cover.layers.images[0].get_pixel(7, 0)[3], 0);
        let front_file = (png(&cutout()), "image/png");
        assert_eq!(files(&bytes).first(), Some(&front_file));
        // BGRA.
        let flat = cover.flat.as_bytes(0).unwrap();
        assert_eq!(flat[..4], [0, 0, 255, 255]);
        assert_eq!(flat[7 * 4..][..4], [255, 0, 0, 255]);
    }

    #[test]
    fn an_archive_of_something_else_is_no_layered_cover() {
        assert!(decode(&packed(&[("1.png", png(&filled(RED)))])).is_none());
        assert!(
            decode(&packed(&[
                ("1.png", b"junk".to_vec()),
                ("2.png", png(&filled(RED)))
            ]))
            .is_none()
        );
    }

    #[rstest]
    #[case::one(1, 0)]
    #[case::two(2, 2)]
    #[case::most(MAX_LAYERS, MAX_LAYERS)]
    #[case::too_many(MAX_LAYERS + 1, 0)]
    fn only_a_sensible_number_of_layers_is_taken(#[case] packed_in: usize, #[case] found: usize) {
        let names: Vec<String> = (0..packed_in).map(|i| format!("{i}.png")).collect();
        let layers: Vec<_> = names
            .iter()
            .map(|name| (name.as_str(), png(&cutout())))
            .collect();
        assert_eq!(files(&packed(&layers)).len(), found);
    }

    #[test]
    fn layers_too_large_to_hold_are_refused() {
        // Only the header of a 6000 × 6000 bitmap: the size alone must be enough.
        let side = 6000_u32.to_le_bytes();
        let huge = [
            &b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0"[..],
            &side,
            &side,
            b"\x01\0\x18\0",
            &[0; 24],
        ]
        .concat();
        let error = unpack(&packed(&[("1.bmp", huge.clone()), ("2.bmp", huge)])).err();
        assert!(error.is_some_and(|e| e.to_string().contains("pixels")));
    }

    #[test]
    fn names_sort_by_their_numbers() {
        let mut names = ["layer10.png", "b/Layer2.png", "layer1.png"];
        names.sort_by_cached_key(|name| natural_key(name));
        assert_eq!(names, ["layer1.png", "b/Layer2.png", "layer10.png"]);
    }
}
