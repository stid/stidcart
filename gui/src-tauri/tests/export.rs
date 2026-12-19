//! AC-230 of the **extract-entries** work-item: the app's export, driven without a window.
//!
//! The oracle is `stidcart extract` through the CLI's library entry point: what the app writes for
//! an entry is what the command writes for the same cart once saved.

use std::path::{Path, PathBuf};

use stidcart_core::{crt, reserved};
use stidcart_gui::document::{Document, Edit};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stidcart-gui-export-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// What `stidcart extract CART INDEX -o OUT` writes.
fn cli_extract(cart: &Path, index: usize, out: &Path) -> Result<Vec<u8>, String> {
    let args = [
        "extract".into(),
        s(cart),
        index.to_string(),
        "-o".into(),
        s(out),
    ];
    stidcart_cli::run(&args)?;
    Ok(std::fs::read(out).unwrap())
}

// AC-230 (RENDER): the export writes the entry as the open cart holds it at the step the editor is
// on, unsaved edits included: the bytes `extract` writes for that cart once saved. The document,
// its unsaved state and its undo history are unchanged.
#[test]
fn ac_230_render_an_export_writes_what_extract_writes_for_the_cart_as_edited() {
    let dir = scratch("edited");
    let mut doc = Document::open(&fixtures().join("c8k.crt")).unwrap();
    doc.apply(Edit::Add {
        paths: vec![
            s(&fixtures().join("ramp.prg")),
            s(&fixtures().join("in_xb8.crt")),
        ],
        aligned: false,
    })
    .unwrap();
    doc.apply(Edit::Rename {
        index: 0,
        name: "re/named".into(),
    })
    .unwrap();
    let before = serde_json::to_value(doc.dto()).unwrap();
    assert_eq!(before["dirty"], true);

    let names: Vec<String> = (0..4).map(|i| doc.export_name(i).unwrap()).collect();
    assert_eq!(
        names,
        ["re_named.prg", "in_8k.crt", "ramp.prg", "in_xb8.crt"]
    );
    for (index, name) in names.iter().enumerate() {
        doc.export(index, &dir.join(name)).unwrap();
    }
    assert_eq!(
        serde_json::to_value(doc.dto()).unwrap(),
        before,
        "the document changed"
    );

    // Save a copy of the same step and ask the command for each entry.
    let saved = dir.join("saved.crt");
    std::fs::write(&saved, doc.bytes()).unwrap();
    for (index, name) in names.iter().enumerate() {
        let want = cli_extract(&saved, index, &dir.join("cli.out")).unwrap();
        assert!(
            std::fs::read(dir.join(name)).unwrap() == want,
            "{name} differs"
        );
    }
    assert!(
        std::fs::read(dir.join("re_named.prg")).unwrap()
            == std::fs::read(fixtures().join("hello.prg")).unwrap()
    );
    assert!(
        std::fs::read(dir.join("in_xb8.crt")).unwrap()
            == std::fs::read(fixtures().join("in_xb8.crt")).unwrap()
    );
}

// AC-230 (RENDER): the export works on a view-only cart.
#[test]
fn ac_230_render_a_view_only_cart_exports() {
    let dir = scratch("viewonly");
    let container = crt::parse(&std::fs::read(fixtures().join("two.crt")).unwrap()).unwrap();
    let mut image = container.image;
    image.write_at(reserved::EAPI_OFFSET, &[0x55; 4]);
    let cart = dir.join("odd.crt");
    std::fs::write(&cart, crt::write(&image, &container.header_name)).unwrap();

    let doc = Document::open(&cart).unwrap();
    assert!(
        doc.dto().read_only.is_some(),
        "the tampered cart must be view-only"
    );
    let out = dir.join(doc.export_name(1).unwrap());
    doc.export(1, &out).unwrap();
    assert!(std::fs::read(&out).unwrap() == std::fs::read(fixtures().join("ramp.prg")).unwrap());
}

// AC-230 (RENDER): an index the cart lacks is refused with `extract`'s reason, writing nothing.
#[test]
fn ac_230_render_an_index_outside_the_cart_is_refused_as_extract_refuses_it() {
    let dir = scratch("range");
    let cart = fixtures().join("two.crt");
    let doc = Document::open(&cart).unwrap();
    let want = cli_extract(&cart, 2, &dir.join("cli.out")).unwrap_err();
    assert_eq!(doc.export(2, &dir.join("app.out")).unwrap_err(), want);
    assert_eq!(doc.export_name(2).unwrap_err(), want);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}
