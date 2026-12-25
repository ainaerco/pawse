use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

struct TestLibrary;

impl pawse_remote::LibraryReader for TestLibrary {
    fn cover(&self, id: i64, size: pawse_remote::CoverSize) -> Option<Vec<u8>> {
        match (id, size) {
            (7, pawse_remote::CoverSize::Small) => Some(b"small-bytes".to_vec()),
            (7, pawse_remote::CoverSize::Large) => Some(b"large-bytes".to_vec()),
            _ => None,
        }
    }

    fn cover_original(&self, id: i64) -> Option<(Vec<u8>, String)> {
        match id {
            7 => Some((b"original-bytes".to_vec(), "image/jpeg".to_string())),
            _ => None,
        }
    }

    fn cover_layers(&self, id: i64) -> Option<Vec<(Vec<u8>, &'static str)>> {
        match id {
            7 => Some(vec![(b"front".to_vec(), "image/webp")]),
            6 => Some(Vec::new()),
            _ => None,
        }
    }

    fn artists(
        &self,
        sort: pawse_remote::ArtistSort,
        desc: bool,
    ) -> Vec<pawse_remote::ArtistEntry> {
        let name = format!("Smoke Artist {sort:?} {desc}");
        vec![pawse_remote::ArtistEntry {
            id: 1,
            name,
            track_count: 1,
            cover_ids: vec![7],
        }]
    }

    fn albums(&self, sort: pawse_remote::AlbumSort, desc: bool) -> Vec<pawse_remote::AlbumEntry> {
        vec![pawse_remote::AlbumEntry {
            id: 3,
            title: format!("Smoke Album {sort:?} {desc}"),
            artist: "Smoke Artist".into(),
            year: Some(2024),
            cover_id: Some(7),
        }]
    }

    fn album_detail(&self, album_id: i64) -> Option<pawse_remote::AlbumDetail> {
        if album_id != 3 {
            return None;
        }
        Some(pawse_remote::AlbumDetail {
            id: 3,
            title: "Smoke Album".into(),
            artist: "Smoke Artist".into(),
            year: Some(2024),
            cover_id: Some(7),
            tracks: vec![pawse_remote::AlbumTrack {
                id: 11,
                title: "Smoke Track".into(),
                track_number: Some(1),
                disc_number: 1,
                duration_ms: 1000,
            }],
        })
    }

    fn artist_detail(&self, artist_id: i64, full: bool) -> Option<pawse_remote::ArtistDetail> {
        if artist_id != 1 {
            return None;
        }
        let title = if full { "Full Album" } else { "Smoke Album" };
        Some(pawse_remote::ArtistDetail {
            id: 1,
            name: "Smoke Artist".into(),
            has_partial: true,
            albums: vec![pawse_remote::ArtistAlbum {
                album_id: Some(3),
                title: title.into(),
                year: Some(2024),
                cover_id: Some(7),
                partial: true,
                tracks: vec![pawse_remote::AlbumTrack {
                    id: 11,
                    title: "Smoke Track".into(),
                    track_number: Some(1),
                    disc_number: 1,
                    duration_ms: 1000,
                }],
            }],
        })
    }

    fn playlists(&self) -> Vec<pawse_remote::PlaylistEntry> {
        vec![pawse_remote::PlaylistEntry {
            id: 5,
            name: "Smoke Playlist".into(),
            track_count: 1,
        }]
    }

    fn playlist_detail(&self, playlist_id: i64) -> Option<pawse_remote::PlaylistDetail> {
        if playlist_id != 5 {
            return None;
        }
        Some(pawse_remote::PlaylistDetail {
            id: 5,
            name: "Smoke Playlist".into(),
            tracks: vec![pawse_remote::PlaylistTrack {
                id: 11,
                title: "Smoke Track".into(),
                artist: Some("Smoke Artist".into()),
                cover_id: Some(7),
                duration_ms: 1000,
            }],
        })
    }

    fn liked(&self) -> Vec<pawse_remote::PlaylistTrack> {
        vec![pawse_remote::PlaylistTrack {
            id: 11,
            title: "Smoke Track".into(),
            artist: Some("Smoke Artist".into()),
            cover_id: Some(7),
            duration_ms: 1000,
        }]
    }

    fn home(&self, search: &str) -> pawse_remote::HomePage {
        pawse_remote::HomePage {
            shelves: vec![pawse_remote::HomeShelf {
                kind: pawse_remote::ShelfKind::MostPlayed,
                days: Some(90),
                albums: vec![pawse_remote::AlbumEntry {
                    id: 3,
                    title: format!("Shelf Album [{search}]"),
                    artist: "Smoke Artist".into(),
                    year: None,
                    cover_id: Some(7),
                }],
            }],
            empty: false,
        }
    }

    fn history(&self, search: &str, limit: usize) -> pawse_remote::HistoryPage {
        pawse_remote::HistoryPage {
            plays: vec![pawse_remote::HistoryPlay {
                track: pawse_remote::PlaylistTrack {
                    id: 11,
                    title: format!("Played [{search}] {limit}"),
                    artist: None,
                    cover_id: None,
                    duration_ms: 1000,
                },
                started_at: 1_700_000_000,
                available: false,
            }],
            more: true,
            empty: false,
        }
    }

    fn lyrics(&self, track_id: i64) -> pawse_remote::TrackLyrics {
        match track_id {
            11 => pawse_remote::TrackLyrics {
                text: Some("[00:01.00]Smoke line".into()),
                searchable: false,
                searching: false,
            },
            _ => pawse_remote::TrackLyrics {
                text: None,
                searchable: true,
                searching: true,
            },
        }
    }
}

#[test]
fn serves_state_snapshot() {
    let addr: SocketAddr = ([127, 0, 0, 1], 18770).into();
    let (handle, rx) = pawse_remote::channel();
    let (commands, _command_rx) = pawse_remote::commands();
    let (_server, _ready) = pawse_remote::spawn(addr, rx, commands, Arc::new(TestLibrary));
    handle.publish(pawse_remote::PlayerState {
        has_track: true,
        title: Some("Smoke Track".into()),
        playing: true,
        volume: 0.5,
        ..Default::default()
    });

    let body = wait_for_state(addr);
    assert!(body.contains("\"v\":4"), "body: {body}");
    assert!(body.contains("Smoke Track"), "body: {body}");
    assert!(body.contains("\"playing\":true"), "body: {body}");
    assert!(body.contains("\"repeat\":\"off\""), "body: {body}");
    assert!(body.contains("\"volume\":0.5"), "body: {body}");

    let queue = try_get(addr, "/api/queue").expect("queue endpoint");
    assert_eq!(queue.trim(), "[]", "queue: {queue}");

    let small = try_get(addr, "/api/cover?id=7&size=small").expect("cover endpoint");
    assert_eq!(small, "small-bytes");
    let large = try_get(addr, "/api/cover?id=7").expect("cover endpoint");
    assert_eq!(large, "large-bytes");
    assert!(try_get(addr, "/api/cover?id=8").is_none());

    let layers = try_get(addr, "/api/cover/layers?id=7").expect("layers endpoint");
    assert_eq!(layers.trim(), r#"["data:image/webp;base64,ZnJvbnQ="]"#);
    let plain = try_get(addr, "/api/cover/layers?id=6").expect("layers endpoint");
    assert_eq!(plain.trim(), "[]");
    assert!(try_get(addr, "/api/cover/layers?id=8").is_none());

    let artists = try_get(addr, "/api/artists").expect("artists endpoint");
    assert!(
        artists.contains("Smoke Artist Name false"),
        "artists: {artists}"
    );
    assert!(artists.contains("\"cover_ids\":[7]"), "artists: {artists}");
    let by_tracks = try_get(addr, "/api/artists?sort=tracks&desc=1").expect("artists endpoint");
    assert!(
        by_tracks.contains("Smoke Artist Tracks true"),
        "artists: {by_tracks}"
    );
    assert!(try_get(addr, "/api/artists?sort=bogus").is_none());

    let albums = try_get(addr, "/api/albums").expect("albums endpoint");
    assert!(
        albums.contains("Smoke Album Artist false"),
        "albums: {albums}"
    );
    let by_year = try_get(addr, "/api/albums?sort=year&desc=1").expect("albums endpoint");
    assert!(
        by_year.contains("Smoke Album Year true"),
        "albums: {by_year}"
    );
    let album = try_get(addr, "/api/album?id=3").expect("album endpoint");
    assert!(album.contains("Smoke Track"), "album: {album}");
    assert!(try_get(addr, "/api/album?id=4").is_none());

    let artist = try_get(addr, "/api/artist?id=1").expect("artist endpoint");
    assert!(artist.contains("Smoke Album"), "artist: {artist}");
    assert!(artist.contains("\"has_partial\":true"), "artist: {artist}");
    let artist_full = try_get(addr, "/api/artist?id=1&full=1").expect("artist endpoint");
    assert!(artist_full.contains("Full Album"), "artist: {artist_full}");
    assert!(try_get(addr, "/api/artist?id=2").is_none());

    let playlists = try_get(addr, "/api/playlists").expect("playlists endpoint");
    assert!(
        playlists.contains("Smoke Playlist"),
        "playlists: {playlists}"
    );

    let playlist = try_get(addr, "/api/playlist?id=5").expect("playlist endpoint");
    assert!(playlist.contains("Smoke Playlist"), "playlist: {playlist}");
    assert!(playlist.contains("Smoke Track"), "playlist: {playlist}");
    assert!(try_get(addr, "/api/playlist?id=6").is_none());

    let liked = try_get(addr, "/api/liked").expect("liked endpoint");
    assert!(liked.contains("Smoke Track"), "liked: {liked}");

    let lyrics = try_get(addr, "/api/lyrics?id=11").expect("lyrics endpoint");
    assert!(
        lyrics.contains(r#""text":"[00:01.00]Smoke line""#),
        "lyrics: {lyrics}"
    );
    assert!(lyrics.contains(r#""searchable":false"#), "lyrics: {lyrics}");
    let missing = try_get(addr, "/api/lyrics?id=12").expect("lyrics endpoint");
    assert!(
        missing.contains(r#""text":null"#)
            && missing.contains(r#""searchable":true"#)
            && missing.contains(r#""searching":true"#),
        "lyrics: {missing}"
    );
}

#[test]
fn home_and_history_answer_like_the_rest_of_the_api() {
    let addr: SocketAddr = ([127, 0, 0, 1], 18771).into();
    let (_handle, rx) = pawse_remote::channel();
    let (commands, command_rx) = pawse_remote::commands();
    let (_server, ready) = pawse_remote::spawn(addr, rx, commands, Arc::new(TestLibrary));
    assert_eq!(ready.blocking_recv().unwrap(), Ok(()));

    let home = try_get(addr, "/api/home").expect("home endpoint");
    assert!(home.contains(r#""kind":"most_played","days":90"#), "{home}");
    assert!(home.contains("Shelf Album []"), "{home}");
    let found = try_get(addr, "/api/home?q=%20two%20words%20").expect("home search");
    assert!(found.contains("Shelf Album [two words]"), "{found}");

    let history = try_get(addr, "/api/history").expect("history endpoint");
    assert!(history.contains("Played [] 200"), "{history}");
    assert!(
        history.contains(r#""id":11,"#)
            && history.contains(r#""started_at":1700000000,"available":false"#)
            && history.contains(r#""more":true"#),
        "{history}"
    );
    let found = try_get(addr, "/api/history?q=x&limit=5").expect("history search");
    assert!(found.contains("Played [x] 5"), "{found}");
    assert!(try_get(addr, "/api/history?limit=-1").is_none());

    let play = r#"{"cmd":"play_history_track","track_id":11,"started_at":1700000000}"#;
    assert_eq!(status(addr, &post(play)), 202);
    assert!(matches!(
        command_rx.try_recv(),
        Ok(pawse_remote::Command::PlayHistoryTrack {
            track_id: 11,
            started_at: 1_700_000_000
        })
    ));
    let queue = r#"{"cmd":"queue_history_track","track_id":11}"#;
    assert_eq!(status(addr, &post(queue)), 202);
    assert!(matches!(
        command_rx.try_recv(),
        Ok(pawse_remote::Command::QueueHistoryTrack { track_id: 11 })
    ));
    let nameless = r#"{"cmd":"play_history_track","track_id":11}"#;
    assert_eq!(status(addr, &post(nameless)), 422);
}

/// The remote has no authentication: the LAN is trusted. A login added later has to cover
/// these routes with the others, and then this test changes for all of them at once.
#[test]
fn every_library_route_is_open_to_a_caller_without_credentials() {
    let addr: SocketAddr = ([127, 0, 0, 1], 18772).into();
    let (_handle, rx) = pawse_remote::channel();
    let (commands, _command_rx) = pawse_remote::commands();
    let (_server, ready) = pawse_remote::spawn(addr, rx, commands, Arc::new(TestLibrary));
    assert_eq!(ready.blocking_recv().unwrap(), Ok(()));

    for path in ["/api/state", "/api/liked", "/api/home", "/api/history"] {
        for credentials in ["", "Authorization: Bearer wrong\r\n"] {
            let request = format!(
                "GET {path} HTTP/1.1\r\nHost: localhost\r\n{credentials}Connection: close\r\n\r\n"
            );
            assert_eq!(status(addr, &request), 200, "{path} {credentials}");
        }
    }
}

fn post(body: &str) -> String {
    format!(
        "POST /api/command HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn status(addr: SocketAddr, request: &str) -> u16 {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply.split(' ').nth(1).unwrap().parse().unwrap()
}

fn wait_for_state(addr: SocketAddr) -> String {
    for _ in 0..50 {
        if let Some(body) = try_get(addr, "/api/state") {
            return body;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("server did not respond on {addr}");
}

fn try_get(addr: SocketAddr, path: &str) -> Option<String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(200)).ok()?;
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    let (head, body) = buf.split_once("\r\n\r\n")?;
    if !head.starts_with("HTTP/1.1 200") {
        return None;
    }
    if body.is_empty() {
        None
    } else {
        Some(body.to_string())
    }
}
