//! AC-223..AC-229 of the **extract-entries** work-item: `stidcart extract`, driven as a binary.
//!
//! The oracle is the fixtures' own inputs (D-081): every reference cart was built from files
//! frozen beside it, so what comes out is compared with the file that went in.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use stidcart_core::{crt, reserved};

fn stidcart() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stidcart"))
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture(name: &str) -> Vec<u8> {
    bytes(&fixtures().join(name))
}

/// A scratch directory unique to the calling test, so cases never see each other's output.
fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stidcart-extract-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Run `stidcart ARGS` inside `dir`, so a default output name lands there.
fn run_in<I, S>(dir: &Path, args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    stidcart().current_dir(dir).args(args).output().unwrap()
}

fn ok(out: &Output) {
    assert!(out.status.success(), "failed: {}", stderr(out));
}

/// The file names in `dir`, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn s(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// AC-223 (CLI): `extract CART N -o FILE` writes the program at index N, as `list` numbers it:
/// the bytes of the `.prg` it was built from, for a plain program, one spilling across banks and
/// one confined to a half. The cart is byte-identical afterwards.
#[test]
fn ac_223_a_program_comes_out_as_the_prg_it_was_built_from() {
    let dir = scratch("223");
    // (cart, index, input): `cult8` holds `hello` confined to ROML beside an Ultimax cart.
    for (cart, index, input) in [
        ("two.crt", "1", "ramp.prg"),
        ("spill.crt", "0", "big.prg"),
        ("cult8.crt", "0", "hello.prg"),
    ] {
        let cart_path = fixtures().join(cart);
        let before = bytes(&cart_path);
        let out_path = dir.join(format!("{cart}.prg"));
        let out = run_in(&dir, ["extract", s(&cart_path), index, "-o", s(&out_path)]);
        ok(&out);
        assert!(bytes(&out_path) == fixture(input), "[{cart}] data differs");
        assert!(bytes(&cart_path) == before, "[{cart}] the cart changed");
    }
}

/// AC-224 (CLI): a cartridge entry comes out as a standalone `.crt`, byte-identical to the
/// `in_*.crt` the reference fixture was built from, and `build` and `edit --add` accept it.
#[test]
fn ac_224_a_cartridge_comes_out_as_the_crt_it_was_built_from() {
    let dir = scratch("224");
    for (cart, index, input) in [
        ("c8k", "1", "in_8k"),
        ("c16k", "1", "in_16k"),
        ("cult8", "1", "in_ult8"),
        ("cult16", "1", "in_ult16"),
        ("cocean", "1", "in_ocean"),
        ("cocean512", "1", "in_ocean512"),
        ("cxb16", "1", "in_xb16"),
        ("cxbult", "1", "in_xbult"),
        ("cxbwide", "0", "in_xbwide"),
        ("cmixed", "3", "in_xb8"),
    ] {
        let cart_path = fixtures().join(format!("{cart}.crt"));
        let out_path = dir.join(format!("{input}.crt"));
        let out = run_in(&dir, ["extract", s(&cart_path), index, "-o", s(&out_path)]);
        ok(&out);
        assert!(
            bytes(&out_path) == fixture(&format!("{input}.crt")),
            "[{cart}] the extracted cartridge differs from {input}.crt"
        );
    }

    // What `build` makes of the extracted file is the reference cart it came out of.
    let rebuilt = dir.join("rebuilt.crt");
    let hello = fixtures().join("hello.prg");
    let extracted = dir.join("in_8k.crt");
    let out = run_in(
        &dir,
        [
            "build",
            "-e",
            "c8k",
            "--menu",
            "easyloader",
            "-o",
            s(&rebuilt),
            s(&hello),
            s(&extracted),
        ],
    );
    ok(&out);
    let (got, want) = (
        crt::parse(&bytes(&rebuilt)).unwrap(),
        crt::parse(&fixture("c8k.crt")).unwrap(),
    );
    assert!(
        got.image.as_bytes() == want.image.as_bytes(),
        "the rebuilt flash image differs from c8k.crt"
    );

    let edited = dir.join("edited.crt");
    let single = fixtures().join("single.crt");
    let out = run_in(
        &dir,
        ["edit", s(&single), "-o", s(&edited), "--add", s(&extracted)],
    );
    ok(&out);
}

/// AC-225 (CLI): without `-o` the file is the stored name plus `.prg` or `.crt` in the current
/// directory, a character a file name can't carry written as `_`, and the path is reported.
#[test]
fn ac_225_the_default_file_is_named_after_the_entry() {
    let dir = scratch("225");
    let cart = fixtures().join("c8k.crt");

    let out = run_in(&dir, ["extract", s(&cart), "0"]);
    ok(&out);
    assert!(stderr(&out).contains("wrote hello.prg"), "{}", stderr(&out));
    let out = run_in(&dir, ["extract", s(&cart), "1"]);
    ok(&out);
    assert!(stderr(&out).contains("wrote in_8k.crt"), "{}", stderr(&out));

    let renamed = dir.join("renamed.crt");
    ok(&run_in(
        &dir,
        [
            "edit",
            s(&cart),
            "-o",
            s(&renamed),
            "--rename",
            "0",
            "a/b\\c:d*e?",
        ],
    ));
    let out = run_in(&dir, ["extract", "renamed.crt", "0"]);
    ok(&out);
    assert_eq!(
        files(&dir),
        ["a_b_c_d_e_.prg", "hello.prg", "in_8k.crt", "renamed.crt"]
    );
    assert!(bytes(&dir.join("a_b_c_d_e_.prg")) == fixture("hello.prg"));
}

/// AC-226 (CLI): an index outside the cart, a missing or malformed index or an unknown option
/// is refused naming the reason, exit non-zero, and no file is written.
#[test]
fn ac_226_a_bad_request_is_refused_and_writes_nothing() {
    let dir = scratch("226");
    let cart = fixtures().join("two.crt");
    for (args, reason) in [
        (vec!["2"], "no entry at index 2"),
        (vec![], "entry index"),
        (vec!["x"], "entry index"),
        (vec!["0", "--frob"], "unknown option '--frob'"),
        (vec!["0", "1"], "one entry"),
        (vec!["0", "-o"], "-o needs"),
    ] {
        let mut full = vec!["extract", s(&cart)];
        full.extend(&args);
        let out = run_in(&dir, &full);
        assert!(!out.status.success(), "{args:?} succeeded");
        assert!(
            stderr(&out).contains(reason),
            "{args:?}: wanted '{reason}' in: {}",
            stderr(&out)
        );
    }
    let out = run_in(&dir, ["extract"]);
    assert!(!out.status.success());
    assert!(
        files(&dir).is_empty(),
        "something was written: {:?}",
        files(&dir)
    );
}

/// AC-227 (CLI): a cart `list` describes but `edit` refuses for its firmware still extracts; one
/// `list` refuses is refused with `list`'s reason.
#[test]
fn ac_227_extract_reads_what_list_reads() {
    let dir = scratch("227");
    let container = crt::parse(&fixture("two.crt")).unwrap();
    let mut image = container.image;
    image.write_at(reserved::EAPI_OFFSET, &[0x55; 4]);
    std::fs::write(
        dir.join("odd.crt"),
        crt::write(&image, &container.header_name),
    )
    .unwrap();

    let edit = run_in(&dir, ["edit", "odd.crt", "--hide", "0"]);
    assert!(!edit.status.success(), "edit must refuse the tampered cart");
    let out = run_in(&dir, ["extract", "odd.crt", "1"]);
    ok(&out);
    assert!(bytes(&dir.join("ramp.prg")) == fixture("ramp.prg"));

    std::fs::write(dir.join("junk.crt"), b"not a cartridge at all").unwrap();
    let list = run_in(&dir, ["list", "junk.crt"]);
    let out = run_in(&dir, ["extract", "junk.crt", "0"]);
    assert!(!out.status.success());
    assert_eq!(stderr(&out), stderr(&list));
}

/// AC-228 (CLI): `extract CART --all DIR` writes every entry, hidden ones included, creating DIR,
/// and reports each path; `--all` next to an index or `-o` is refused.
#[test]
fn ac_228_all_writes_every_entry_into_a_directory() {
    let dir = scratch("228");
    let hidden = dir.join("hidden.crt");
    ok(&run_in(
        &dir,
        [
            "edit",
            s(&fixtures().join("cmixed.crt")),
            "-o",
            s(&hidden),
            "--hide",
            "4",
        ],
    ));

    let out = run_in(&dir, ["extract", "hidden.crt", "--all", "out/deep"]);
    ok(&out);
    let target = dir.join("out/deep");
    assert_eq!(
        files(&target),
        [
            "big.prg",
            "hello.prg",
            "in_16k.crt",
            "in_8k.crt",
            "in_ult16.crt",
            "in_xb8.crt",
            "ramp.prg"
        ]
    );
    for name in files(&target) {
        assert!(
            bytes(&target.join(&name)) == fixture(&name),
            "{name} differs"
        );
        assert!(stderr(&out).contains(&name), "{name} not reported");
    }

    for args in [
        vec!["extract", "hidden.crt", "0", "--all", "x"],
        vec!["extract", "hidden.crt", "--all", "x", "-o", "y"],
        vec!["extract", "hidden.crt", "--all"],
    ] {
        let out = run_in(&dir, &args);
        assert!(!out.status.success(), "{args:?} succeeded");
    }
    assert!(!dir.join("x").exists());
}

/// AC-229 (CLI): under `--all` a file name already taken by an earlier entry of the call,
/// compared ignoring case, gets `-2`, `-3` and so on before the extension, in directory order.
#[test]
fn ac_229_all_numbers_a_file_name_that_is_taken() {
    let dir = scratch("229");
    let (hello, ramp, big) = (
        fixtures().join("hello.prg"),
        fixtures().join("ramp.prg"),
        fixtures().join("big.prg"),
    );
    ok(&run_in(
        &dir,
        ["build", "-o", "three.crt", s(&hello), s(&ramp), s(&big)],
    ));
    ok(&run_in(
        &dir,
        [
            "edit",
            "three.crt",
            "--rename",
            "1",
            "HELLO",
            "--rename",
            "2",
            "hello",
        ],
    ));

    ok(&run_in(&dir, ["extract", "three.crt", "--all", "out"]));
    let target = dir.join("out");
    assert_eq!(files(&target), ["HELLO-2.prg", "hello-3.prg", "hello.prg"]);
    assert!(bytes(&target.join("hello.prg")) == fixture("hello.prg"));
    assert!(bytes(&target.join("HELLO-2.prg")) == fixture("ramp.prg"));
    assert!(bytes(&target.join("hello-3.prg")) == fixture("big.prg"));
}
