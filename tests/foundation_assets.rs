//! Native checks for the vendored assets used by the foundation shell.

use std::fs;
use std::path::{Path, PathBuf};

use caw_and_check_core::pieces::{ACTIVE_PIECE_SET, PieceSet, all_pieces};

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn all_twelve_sahne_svgs_are_vendored() {
    let piece_dir = project_root()
        .join("assets/pieces")
        .join(PieceSet::Sahne.folder());
    let mut svg_files: Vec<String> = fs::read_dir(&piece_dir)
        .expect("piece directory should exist")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            (path.extension().and_then(|ext| ext.to_str()) == Some("svg"))
                .then(|| path.file_name().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    svg_files.sort();

    assert_eq!(svg_files.len(), 12, "expected twelve vendored chess SVGs");

    for piece in all_pieces() {
        let relative_path = piece.asset_path(ACTIVE_PIECE_SET);
        let full_path = project_root().join(&relative_path);
        let source = fs::read_to_string(&full_path)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", full_path.display()));

        assert!(source.contains("<svg"), "{relative_path} should be an SVG");
        assert!(
            source.contains("viewBox=\"0 0 100 100\""),
            "{relative_path} should keep the original 100x100 viewBox"
        );
        assert!(
            !source.contains("https://") && !source.contains("href=\"http"),
            "{relative_path} must not reference remote artwork"
        );
    }
}

#[test]
fn sahne_license_is_preserved() {
    let license_path = project_root().join("assets/pieces/sahne/LICENSE");
    let license = fs::read_to_string(&license_path).expect("MIT-0 license should be vendored");

    assert!(license.contains("MIT No Attribution"));
    assert!(license.contains("Copyright 2026 BarioIsCoding"));
    assert!(license.contains("Permission is hereby granted"));
}

#[test]
fn analysis_image_is_vendored_uncropped_png() {
    let image_path = project_root().join("assets/Untitled.png");
    let bytes = fs::read(&image_path).expect("Untitled.png should be vendored");

    assert!(bytes.len() > 10_000, "image should be a complete PNG");
    assert_eq!(
        &bytes[..8],
        b"\x89PNG\r\n\x1a\n",
        "file should have a PNG signature"
    );

    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    assert_eq!(
        (width, height),
        (517, 609),
        "image dimensions must be preserved"
    );
}

#[test]
fn shell_assets_exist() {
    for relative in [
        "assets/coach/rook-crow.svg",
        "assets/brand/favicon.svg",
        "assets/fonts/fredoka/Fredoka-Variable.ttf",
        "assets/fonts/fredoka/OFL.txt",
        "assets/fonts/nunito/Nunito-Variable.ttf",
        "assets/fonts/nunito/OFL.txt",
        "styles/main.css",
        "index.html",
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
    ] {
        let path = project_root().join(relative);
        assert!(path.is_file(), "{relative} should exist");
        assert!(
            fs::metadata(&path).unwrap().len() > 0,
            "{relative} should not be empty"
        );
    }
}

#[test]
fn license_and_notices_are_copied_and_embedded() {
    let index = fs::read_to_string(project_root().join("index.html")).unwrap();
    assert!(
        index.contains("data-trunk rel=\"copy-file\" href=\"LICENSE\""),
        "Trunk should copy LICENSE into dist/"
    );
    assert!(
        index.contains("data-trunk rel=\"copy-file\" href=\"THIRD_PARTY_NOTICES.md\""),
        "Trunk should copy THIRD_PARTY_NOTICES.md into dist/"
    );

    let dialogs = fs::read_to_string(project_root().join("src/components/dialogs.rs")).unwrap();
    assert!(
        dialogs.contains("include_str!(\"../../LICENSE\")"),
        "the About dialog should embed the canonical LICENSE file"
    );
    assert!(
        dialogs.contains("include_str!(\"../../THIRD_PARTY_NOTICES.md\")"),
        "the About dialog should embed the canonical third-party notices"
    );
}

#[test]
fn runtime_sources_do_not_hotlink_remote_assets() {
    for relative in ["src", "styles"] {
        assert_no_remote_urls(&project_root().join(relative));
    }
}

fn assert_no_remote_urls(path: &Path) {
    if path.is_file() {
        let text = fs::read_to_string(path).expect("runtime source should be UTF-8");
        assert!(
            !text.contains("http://") && !text.contains("https://"),
            "{} would hotlink a remote resource",
            path.display()
        );
        return;
    }

    for entry in fs::read_dir(path).expect("source directory should be readable") {
        assert_no_remote_urls(&entry.unwrap().path());
    }
}
