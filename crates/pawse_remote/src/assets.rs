use axum::{
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
struct WebAssets;

pub async fn static_handler(uri: Uri) -> Response {
    let trimmed = uri.path().trim_start_matches('/');
    let path = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    match WebAssets::get(path) {
        Some(file) => serve_file(path, file.data.into_owned()),
        None => match WebAssets::get("index.html") {
            Some(index) => serve_file("index.html", index.data.into_owned()),
            None => (StatusCode::NOT_FOUND, "not found").into_response(),
        },
    }
}

fn serve_file(path: &str, data: Vec<u8>) -> Response {
    ([(header::CONTENT_TYPE, content_type_for(path))], data).into_response()
}

fn content_type_for(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::content_type_for;

    // Reads web/public, not the embedded dist, which exists only after `npm run build`.
    #[test]
    fn the_manifest_and_its_icons_are_typed_and_present() {
        let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/public");
        let text = std::fs::read_to_string(public.join("manifest.webmanifest")).unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            content_type_for("manifest.webmanifest"),
            "application/manifest+json"
        );
        for icon in manifest["icons"].as_array().unwrap() {
            let src = icon["src"].as_str().unwrap().trim_start_matches('/');
            assert_eq!(content_type_for(src), "image/png", "{src}");
            let png = std::fs::read(public.join(src)).unwrap();
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            let size = format!("{}x{}", side(16), side(20));
            assert_eq!(icon["sizes"].as_str(), Some(size.as_str()), "{src}");
        }
    }
}
