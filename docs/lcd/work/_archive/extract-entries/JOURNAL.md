# JOURNAL — extract-entries

<!-- lcd-resume:v1 -->
## NOW
- **Lane:** Standard
- **Goal:** An entry can be taken out of a cart as the file that went in, a program as a `.prg` and a cartridge as a standalone `.crt`: `stidcart extract` on the command line, Export… in the app.
- **Next action:** done; PR #124 waits for the owner's review and merge
- **Branch:** feat/extract-entries  ·  **Updated:** 2026-12-19

## STEPS
- [x] S0 — triage, plan, the owner's three scope answers, AC-223..AC-231 claimed
- [x] S1 — `docs/format/easyflash-cart-format.md`: what a standalone image of each of the nine kinds holds (id, EXROM/GAME, chip type, packet addresses and order), from the existing derivation rules and `fixtures/make_inputs.py`; log D-081
- [x] S2 — core, test first (`crates/stidcart-core/tests/extract.rs`): `read::entries(bytes) -> Result<Vec<Entry>, ReadError>`, the loop now inside `load_inner` moved out and used by both, with no firmware check of its own
- [x] S3 — core, test first (same file): `Cartridge::to_crt()`, the inverse of `from_crt`, plus the packet writer it needs in `crt.rs`
- [x] S4 — CLI, tests first (`crates/stidcart-cli/tests/extract.rs`): `extract CART N [-o FILE]`, AC-223..AC-227
- [x] S5 — CLI, tests first: `extract CART --all DIR`, AC-228, AC-229
- [x] S6 — usage text, `docs/guide/cli.md`, README command table
- [x] S7 — GUI Rust, test first (`gui/src-tauri/tests/export.rs`): `export_entry(index, path)` writing the entry of the step the editor is on, AC-230
- [x] S8 — GUI frontend, test first (`EntryMenu.test.ts`): Export… on every entry's menu, a save dialog proposing the name and extension, AC-231; `docs/guide/app.md`
- [x] S9a — an extracted generic cartridge attached and run in VICE (`menu_boot.rs`); `gate.sh --all` green; audit PASS (test-presence)
- [x] S9b — live check of the app: Export… on an editable cart and on a view-only one
- [x] S10a — closeout line, fold into SPEC.md
- [x] S10b — PR #124

## DECISIONS (this work-item)
- The owner's choices, 2026-12-19, through the question dialog: cartridge entries are extracted in this work-item, not refused; `--all` numbers a clashing file name instead of refusing; the command and the app's Export… ship together.
- Extract reads at the `inspect` standard, not `load`'s: nothing is rebuilt, so a cart `edit` refuses for its firmware still gives up its entries (D-011). → D-081 at S1.
- The index is the one `list` prints, so `STIDCART.META` is never a target.
- The core returns entries and cartridge bytes; file names, numbering, overwriting and directories are the CLI's and the app's (MAP: no I/O policy in core).
- An extracted `.crt` carries what `from_crt` reads and no more: name, kind, the two bank runs. Hidden, alignment, metadata and the subdirectory bit belong to the directory entry and are not in the file.

## OPEN QUESTIONS
- none. Settled in S1 (format doc, D-081): Ocean writes `00 00`, Ocean 512k `00 01`; an xbank is one half per packet.

## EDIT BOUNDARY (paths this work may touch)
- `docs/format/easyflash-cart-format.md`
- `crates/stidcart-core/src/read.rs`
- `crates/stidcart-core/src/cartridge.rs`
- `crates/stidcart-core/src/crt.rs`
- `crates/stidcart-core/tests/extract.rs`
- `crates/stidcart-cli/src/lib.rs`
- `crates/stidcart-cli/tests/extract.rs`
- `crates/stidcart-cli/tests/menu_boot.rs`
- `crates/stidcart-core/src/lib.rs`
- `gui/src/lib/viewer.svelte.ts`
- `gui/src/lib/viewer.test.ts`
- `gui/src/App.test.ts`
- `CLAUDE.md`
- `CONTRIBUTING.md`
- `gui/src-tauri/src/lib.rs`
- `gui/src-tauri/src/document.rs`
- `gui/src-tauri/tests/export.rs`
- `gui/src-tauri/tests/contract.rs`
- `gui/src/lib/host.ts`
- `gui/src/lib/types.ts`
- `gui/src/lib/EntryMenu.svelte`
- `gui/src/lib/EntryMenu.test.ts`
- `gui/src/lib/Listing.svelte`
- `gui/src/App.svelte`
- `docs/guide/cli.md`
- `docs/guide/app.md`
- `README.md`
- `docs/lcd/SPEC.md`
- `docs/lcd/DECISIONS.md`
- `docs/lcd/triage-log.md`
- `.claude/rules/lcd-conventions.md`
<!-- /lcd-resume -->

---

## Acceptance criteria

**AC-223** (surfaces: CLI): `extract CART N -o FILE` writes the program at index N, as `list` numbers it, to FILE: the bytes of the `.prg` it was built from, load address first. This holds for a plain program, one spilling across banks and one confined to a half. CART is byte-identical afterwards.

**AC-224** (surfaces: CLI): `extract CART N -o FILE` on a cartridge entry writes a standalone `.crt` that `build` and `edit --add` accept, giving an entry of the same kind, name and bank data. For every reference fixture built from an `in_*.crt` input, the file is byte-identical to that input.

**AC-225** (surfaces: CLI): without `-o`, the file is the stored name plus `.prg` or `.crt`, in the current directory, with any character a file name can't carry (`/`, `\`, `:`, control characters and the others Windows forbids) written as `_`. The command prints the path it wrote.

**AC-226** (surfaces: CLI): an index outside the cart, a missing index or an unknown option is refused naming the reason, exit non-zero, and no file is written.

**AC-227** (surfaces: CLI): a cart `list` describes but `edit` refuses for its firmware regions still extracts; one `list` refuses (EasyFS1, malformed) is refused with `list`'s reason.

**AC-228** (surfaces: CLI): `extract CART --all DIR` writes every entry, hidden ones included, to DIR under the AC-225 names, creating DIR if missing, and prints each path. `--all` next to an index or `-o` is refused.

**AC-229** (surfaces: CLI): under `--all`, an entry whose file name is already taken by an earlier entry of the call, compared ignoring case, gets `-2`, `-3` and so on before the extension, in directory order.

**AC-230** (surfaces: RENDER): the app's export writes the entry as the open cart holds it at the step the editor is on, unsaved edits included: the bytes `extract` writes for that cart once saved. It works on a view-only cart, and the open document, its unsaved state and its undo history are unchanged.

**AC-231** (surfaces: RENDER): every entry's menu offers Export…, which opens a save dialog proposing the AC-225 name with `.prg` or `.crt`; cancelling writes nothing, and a failed write shows the reason and changes nothing.

## Notes for the build

- `load_inner` (`read.rs`) already turns each `DirEntry` into a `Program` (`read_program` for `Prg`, `read_confined` for `PrgRomL`/`PrgRomH`) or a `Cartridge` (`Cartridge::read_from`). S2 moves that loop into `entries`, called after `read_directory`; `load_inner` keeps `verify_regions` and builds from the same vector. Parity and round-trip tests stay green untouched.
- `Cartridge::to_crt` is the inverse of the three derivations in `cartridge.rs` (`generic`, `ocean`, `xbank`). `fixtures/make_inputs.py` states the layout of each `in_*.crt` (id, EXROM/GAME, chip type, packets), and each image's header name is its stem, so byte identity with the inputs is reachable and is the test. Two more tests: `from_crt(to_crt(c))` gives `c` back for all nine kinds, and a subdirectory-flagged xbank (`cxb16sub.crt`) extracts as a plain xbank.
- `crt::write` only writes a full EasyFlash image today; S3 adds the general header-and-packets writer beside it rather than a second copy in `cartridge.rs`.
- The oracle decays (MAP): `ndeft` has no extract, so the fixtures prove the inverse and nothing proves a real emulator takes the file. The `in_*.crt` bodies are byte ramps and boot nothing. S9 therefore needs one bootable cartridge: build a small 8k cart whose code writes a marker, add it to a cart, extract it, attach it in VICE and break on the marker, gated on `vice::require_tool`. If that turns out to need a new fixture, record it in `fixtures/MANIFEST.md`.
- CLI `extract` goes beside `list` in `run`'s dispatch. `write_replacing` is reused for the file. Existing files are overwritten, as `build -o` does; AC-229's numbering looks only at names within the call.
- GUI: `Document` holds saved images, so the export reads `Document::bytes()` through `read::entries`. A view-only document holds the file's bytes as opened; check in S7 that this path does not go through `load`.
- Scope: `crates/` sources run root tests, the 17 cart boots and the GUI gate; `gui/` runs the GUI gate; `docs/format/` is prose. No new path needs a `scope.sh` rule.
- Out of this work-item: dragging a row out to Finder, `list --json`, the TOML export.

## LOG (append-only; not read on resume)

- 2026-12-19 — triage → Standard (5 signals). Plan written with programs only; the owner chose to include cartridge entries, to number clashing names and to ship the app's Export… with the command. Plan rewritten: S1 and S3 added, ACs renumbered to AC-223..AC-231.
- 2026-12-19 — S1: format doc section "A cartridge entry as a standalone image" and D-081. VICE's manual (read the same day) gives the generic header values and says VICE loads no id 33 image, so an xbank has no emulator check.
- 2026-12-19 — S2, S3: `read::entries`, `Cartridge::to_crt`, `crt::write_packets`. Two fixtures name an entry differently from its input (`cxb16a` "aligned", `cxb16sub` "hello2"); the core test maps them.
- 2026-12-19 — S4..S6: `extract` and `--all`, guide and README. The path is reported on stderr as `wrote PATH`, the wording `build` and `edit` use.
- 2026-12-19 — S7, S8: refinement: the file name and file bytes moved into the core (`Entry::file_name`, `Entry::to_file`) so the app does not copy the command's rule. A view-only cart had no entry menu at all, so its rows got a right-click menu with Export… and Show in Hex Viewer; without it AC-230's view-only export could not be reached from the window.
- 2026-12-19 — S9a: the boot went into `menu_boot.rs`, where the marker carts and helpers are, not `boot.rs`. The cart set is 18 boots (CLAUDE.md, CONTRIBUTING.md).
- 2026-12-19 — audit: PASS (test-presence). `gate.sh --all` green. Closeout check: ACs unchanged since approval; files outside the first boundary were `CONTRIBUTING.md`, `menu_boot.rs`, `stidcart-core/src/lib.rs`, `App.test.ts`, `viewer.svelte.ts`, `viewer.test.ts`, each explained above and now listed in the boundary.
- 2026-12-19 — reconciled: folded AC-223..AC-229 → SPEC.md/CLI, AC-230..AC-231 → SPEC.md/RENDER, one row → SPEC.md/Internal.
- 2026-12-19 — S9b: live check in the dev build on macOS. Editable cart (a copy of `c8k.crt`): the entry menu shows Export… above Show in Hex Viewer, the dialog proposes `in_8k.crt`, the written file is byte-identical to `fixtures/in_8k.crt`, and the window stays unedited. View-only cart (`two.crt` with 32 EAPI bytes zeroed): the row's right-click menu holds Export… and Show in Hex Viewer only, the written `ramp.prg` is byte-identical to the fixture, and the cart file is unchanged. PR #124 opened.
