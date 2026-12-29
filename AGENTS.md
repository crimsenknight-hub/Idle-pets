# Pitterpat

An animal that follows the cursor. One Rust workspace, no other languages apart from the two desktop scripts, the page's HTML and CSS, and the few lines of `worker.js` that start the site's workers.

| Crate | What it does |
|---|---|
| `crates/core` | Animals, animation, physics, drawing. No operating system code; runs in the app, the trainer and the browser |
| `crates/app` | The `pitterpat` program: window, tray, settings, cursor styles. One file or folder per system in `src/platform` |
| `crates/gym` | Trains the walking networks and writes `assets/gaits` |
| `crates/web` | The website, compiled to WebAssembly with trunk |

Read `hot.md` first: it says what is in progress. Then grep `index.md` and open only the `wiki/` page it points to.

## How a frame is made

Each file in `animals/` holds one animal: rounded shapes on the 33 bones of `anatomy.rs`, its coats, its gait, and its habits with the hand-made poses for each move. `sdf.rs` and `model.rs` melt the shapes into one skinned mesh. `pet.rs` decides what the animal does; `sim.rs` and `policy.rs` walk it, `flesh.rs` swings its ears, tail and belly, `den.rs` is where it hides. `glide.rs` flies the birds and slides the penguin. `swim.rs` and `pet/paddle.rs` swim the sea animals, which have no legs and no network; `animals/sea.rs` holds their shared shapes. `swat.rs` puts a paw or beak on a click, `loft.rs` swings and drops it when it is picked up, `daze.rs` makes it dizzy, and `leash.rs` keeps it at the pointer in the instant mode. `--example film` draws any of these as a strip. `raster.rs` paints the mesh with soft light and `contour.rs` draws the smooth outline.

On the website, `page.rs` only handles taps and positions. Three workers (`hand.rs`) build, move and draw the animals, and `pace.rs` gives up smoothing first and then sharpness on slow phones. Nothing heavy belongs on the page's own thread.

## Settings

Settings… in the tray opens a page that the program serves from files built into the binary. The server binds `127.0.0.1` only, runs only while the page is in use, and requires the per-session secret plus exact Host and Origin checks. `crates/core/src/link.rs` is what the page and the app agree on. The page has no update actions and no remote site.

## Ethos

- No comments in the code. If something needs explaining, rename it or split it.
- A rule worth having is a test. Don't write it down here as well.
- When something breaks, add the test or lint that would have caught it, not a note. Rules about the repo itself are in `crates/core/tests/repo.rs`, and the built website is opened in a browser by `crates/web/tests/page.rs`.
- Motion depends on time, never on frames. Anything that costs work while the animal is asleep or paused is a bug.
- Shapes are round and few. If a detail can't be seen at 96 pixels, leave it out.
- It never reads the keyboard, and this fork never goes online. The settings page is local only.
- Eyes are small flat dots without shine. Colours are pastel.

## Add an animal

1. Give it a file in `animals/` with at least two coats, its real proportions, its habits and a den, and add it to `Species`, `ALL`, `id`, `blueprint` and `habits` in `animals/mod.rs`.
2. Give it a voice in `voice.rs`.
3. Look at it: `cargo run --release -p pitterpat-core --example portrait -- out.pam newt 400`.
4. If it walks, train it: `cargo run --release -p pitterpat-gym -- newt 2600`, then add the file to `gaits.rs`. If it swims, give it a `Swim` instead.
5. Run the tests. They check that it walks, turns, reaches the cursor, naps with its eyes closed and stays inside its canvas.

Changing an animal's legs or weight means training it again.

## Checks

```sh
cargo fmt --check
trunk build --config crates/web/Trunk.toml
cargo test --workspace
cargo clippy --workspace --all-targets
cargo clippy -p pitterpat-web --target wasm32-unknown-unknown
cargo clippy -p pitterpat --target x86_64-pc-windows-gnu --target aarch64-apple-darwin
```

CI runs the same list with the Rust version in `rust-toolchain.toml`. `scan.yml` runs CodeQL and `cargo deny check` beside it, on every push to `main` and once a week, and never holds back the site. If the `site` workflow fails on `main`, fix that before anything else. The page test needs Chrome or Chromium on `PATH`, or its path in `CHROME`, and skips itself without one. `site.yml` builds with trunk offline and names each tool's version, so a new `wasm-bindgen` in `Cargo.lock` needs the same version there; a test says so.

Running the app with a cursor style changes your real cursor. `pitterpat cursor off` puts it back.

## Memory

- `hot.md`: what is in progress, what is next, and questions for the owner. Refresh it, and its `As of` date, when the focus moves.
- `log.md`: what git can't record, such as choices, dead ends and results from real machines. Most commits need no entry. Add new ones at the bottom.
- `wiki/`: one idea per page, each with a row in `index.md`.

## Release

Pushing to `main` tests everything and publishes the site. Pushing a tag such as `v0.2.0` builds the downloads; the version in `Cargo.toml` has to match it. Run the `release` workflow by hand first to build and test on every system without publishing. If the app starts to write, read or fetch something new, `SECURITY.md` has to say so.
