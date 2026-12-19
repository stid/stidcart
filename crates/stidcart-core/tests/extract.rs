//! Taking entries back out of an image (D-081): `read::entries` and `Cartridge::to_crt`.
//!
//! The oracle is the fixtures' own inputs. Every reference image was built from files that are
//! frozen beside it, and each entry is named after its input's stem, so what comes out of an image
//! is compared with the file of that name.

use std::path::{Path, PathBuf};
use stidcart_core::cartridge::CartridgeError;
use stidcart_core::directory::EntryType;
use stidcart_core::image::BANK_SIZE;
use stidcart_core::{crt, read, reserved, Cartridge, Entry};

const FIXTURES: &[&str] = &[
    "single",
    "named",
    "two",
    "spill",
    "c8k",
    "c16k",
    "cult8",
    "cult16",
    "cocean",
    "cocean512",
    "cxb16",
    "cxb16a",
    "cxb16sub",
    "cxbult",
    "cmixed",
    "cxbwide",
];

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures_dir().join(name)).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
}

#[test]
fn every_entry_of_every_reference_image_comes_out_as_the_input_it_was_built_from() {
    let (mut programs, mut kinds) = (0, std::collections::BTreeSet::new());
    for cart in FIXTURES {
        let entries = read::entries(&fixture(&format!("{cart}.crt")))
            .unwrap_or_else(|e| panic!("[{cart}] {e}"));
        assert!(!entries.is_empty(), "[{cart}] no entries");
        for entry in &entries {
            match entry {
                Entry::Program(p) => {
                    // `cxb16sub` is `cxb16` with entry 0 renamed to "hello2" by the reference.
                    let stem = if p.name == "hello2" { "hello" } else { &p.name };
                    let want = fixture(&format!("{stem}.prg"));
                    assert!(p.data == want, "[{cart}] program {} differs", p.name);
                    programs += 1;
                }
                Entry::Cartridge(c) => {
                    // `cxb16a` was built from `in_xb16.crt,aligned,a`, which names the entry
                    // "aligned"; the name is the one header field the input does not share.
                    let stem = if c.name == "aligned" {
                        "in_xb16"
                    } else {
                        &c.name
                    };
                    let got = c
                        .clone()
                        .with_name(stem)
                        .to_crt()
                        .unwrap_or_else(|e| panic!("[{cart}] {}: {e}", c.name));
                    let want = fixture(&format!("{stem}.crt"));
                    assert!(got == want, "[{cart}] cartridge {} differs", c.name);
                    kinds.insert(c.kind as u8);
                }
            }
        }
    }
    assert!(programs > 0);
    assert_eq!(kinds.len(), EntryType::CARTRIDGES.len(), "kinds seen");
}

#[test]
fn entries_are_what_load_builds_from() {
    for cart in FIXTURES {
        let bytes = fixture(&format!("{cart}.crt"));
        let loaded = read::load(&bytes).unwrap_or_else(|e| panic!("[{cart}] {e}"));
        assert_eq!(read::entries(&bytes).unwrap(), loaded.entries(), "[{cart}]");
    }
}

#[test]
fn a_cart_load_refuses_for_its_firmware_still_gives_up_its_entries() {
    let container = crt::parse(&fixture("two.crt")).unwrap();
    let mut image = container.image;
    image.write_at(reserved::EAPI_OFFSET, &[0x55; 4]);
    let bytes = crt::write(&image, &container.header_name);

    assert!(
        read::load(&bytes).is_err(),
        "the tampered cart must not load"
    );
    let entries = read::entries(&bytes).unwrap();
    let names: Vec<&str> = entries.iter().map(Entry::name).collect();
    assert_eq!(names, ["hello", "ramp"]);
    assert!(entries[1].as_program().unwrap().data == fixture("ramp.prg"));
}

#[test]
fn an_image_the_listing_refuses_gives_no_entries() {
    assert!(read::entries(b"not a cartridge").is_err());
}

#[test]
fn the_metadata_entry_is_not_one_of_the_entries() {
    let mut builder = read::load(&fixture("two.crt")).unwrap();
    builder
        .set_meta(0, stidcart_core::meta::Field::Title, "a title")
        .unwrap();
    let entries = read::entries(&builder.build().unwrap()).unwrap();
    let names: Vec<&str> = entries.iter().map(Entry::name).collect();
    assert_eq!(names, ["hello", "ramp"]);
    assert_eq!(
        entries[0].meta().get(stidcart_core::meta::Field::Title),
        "a title"
    );
}

/// What `from_crt` reads from a `.crt`: everything but the directory entry's own flags.
fn as_read(c: &Cartridge) -> Cartridge {
    Cartridge::from_crt(&c.to_crt().unwrap()).unwrap()
}

#[test]
fn a_standalone_image_reads_back_as_the_same_cartridge() {
    for cart in FIXTURES {
        for entry in read::entries(&fixture(&format!("{cart}.crt"))).unwrap() {
            let Entry::Cartridge(c) = entry else { continue };
            let back = as_read(&c);
            assert_eq!(
                (back.kind, &back.name, back.roml_at, back.romh_at),
                (c.kind, &c.name, c.roml_at, c.romh_at),
                "[{cart}]"
            );
            assert!(back.roml == c.roml && back.romh == c.romh, "[{cart}] data");
        }
    }
}

#[test]
fn the_directory_entrys_flags_are_not_in_the_file() {
    let entries = read::entries(&fixture("cxb16sub.crt")).unwrap();
    let c = entries
        .iter()
        .find_map(Entry::as_cartridge)
        .expect("an xbank");
    assert!(c.subdir, "the fixture carries the subdirectory bit");
    let back = as_read(c);
    assert!(!back.subdir && !back.hidden && !back.align_64k);
}

fn ocean(roml_banks: usize, romh_banks: usize) -> Cartridge {
    let ramp = |n: usize, seed: usize| -> Vec<u8> {
        (0..n * BANK_SIZE)
            .map(|i| ((i * 7 + seed + i / BANK_SIZE) % 251) as u8)
            .collect()
    };
    let mut c = Cartridge::from_crt(&fixture("in_ocean.crt")).unwrap();
    c.roml = ramp(roml_banks, 3);
    c.romh = ramp(romh_banks, 5);
    c.romh_at = if romh_banks == 0 { 0 } else { roml_banks as u8 };
    c
}

#[test]
fn the_smaller_ocean_sizes_read_back_too() {
    // No fixture holds a 32 or 128 KiB Ocean cart, so these are checked by the round trip alone.
    for banks in [4, 16] {
        let c = ocean(banks, 0);
        assert_eq!(as_read(&c), c, "{banks} banks");
    }
}

#[test]
fn a_shape_no_standalone_image_has_is_refused() {
    // 24 banks is no Ocean size: a directory from another tool could still describe it.
    let c = ocean(16, 8);
    assert!(matches!(c.to_crt(), Err(CartridgeError::Geometry { .. })));
}

#[test]
fn a_file_name_is_the_stored_name_with_what_no_file_name_carries_replaced() {
    use stidcart_core::Program;
    let name = |n: &str| Entry::from(Program::new(n, vec![1, 8])).file_name();
    assert_eq!(name("Hello World"), "Hello World.prg");
    assert_eq!(name("a/b\\c:d*e?f\"g<h>i|j"), "a_b_c_d_e_f_g_h_i_j.prg");
    let cart = Cartridge::from_crt(&fixture("in_8k.crt")).unwrap();
    assert_eq!(Entry::from(cart).file_name(), "in_8k.crt");
}
