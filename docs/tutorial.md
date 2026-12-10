# Render your first image

You will build Lumen from source, render its reference scene to a PNG file, and see the property
Lumen exists for: the image is the same bytes however it is computed. It takes a Rust toolchain
and a network connection for the first build; nothing else.

## Before you begin

- **Rust 1.96.0**, through [rustup](https://rustup.rs/). The repository's `rust-toolchain.toml`
  pins it, and rustup installs it on the first `cargo` command in the checkout; if yours does
  not, run `rustup toolchain install 1.96.0` there. Without rustup, any Rust 1.96 or later
  builds it (`rust-version` in `Cargo.toml`), but 1.96.0 is the toolchain CI tests.
- **Git and a network connection** for the first build: Cargo fetches Lumen's only dependency,
  Bunny's crates, from `https://github.com/flyingrobots/bunny` at the commit `Cargo.lock` pins.
  Lumen uses no crates.io crate.
- About 7 MB of disk for the checkout, 30 MB for the build in `target/` and 7 MB for the
  downloaded Bunny sources in Cargo's home (measured on aarch64 Linux).

## 1. Get the source

```sh
git clone https://github.com/flyingrobots/lumen
cd lumen
```

## 2. Render the reference scene

```sh
cargo run --release -p lumen -- render --out first.png
```

The first run compiles Bunny and Lumen with whole-program optimization, which takes a while;
later runs start at once. Cargo's own lines (`Compiling ...`, `Finished ...`, `Running ...`) go
to standard error. Then `lumen` prints three lines, each one JSON object: the render's
`provenance` when it starts, then its `result` and its `timings`. The first line below is
exact. The second is abridged: it leaves out `threads` and `threads_asked`, which depend on your
machine, and every member it shows is exact. The `timings` line, whose times vary from run to
run, is left out:

```text
{"schema":"lumen-message/1","type":"provenance","scene":"lumen-reference-scene/4","integrator":"lumen-diffuse-path/1","shading":"bunny-diffuse-shading/1","sampler":"bunny-sobol-owen/1","tone":"bunny-tone-srgb/1","encoding":"bunny-rgba8-opaque/1","bunny":"2cd551e248d55407a8f27e84dcb26d1b1d8768bd","width":320,"height":180,"pixels":57600,"samples":4,"seed":0,"bounces":1,"scene_content":"sha256:f2405288d483691cd3ec16ac2c96de641ea24d26ced3febc1f44c3a13feb3594"}
{"schema":"lumen-message/1","type":"result","width":320,"height":180,"band_rows":1,"rays":{"total":616658,"closest":406903,"shadow":209755},"image":"sha256:d6e4ff7d768e266a30e54a04d62f6a13aeeebd2f6f68f8783faaaff9c7f505a8","png":{"path":"first.png","bytes":230699}}
```

`first.png` is a 320 by 180 picture: a red bumpy sphere, a blue octahedron and a green Stanford
bunny on a pale floor before a stone wall, lit low from the right, with long shadows. Open it
with any image viewer.

The `image` member of `result` is the image hash: the SHA-256 of the picture's raw pixel bytes.
If yours differs from the value above, something is wrong: Lumen promises this exact value on
every machine CI checks, and a test (`tests/tutorial.rs`) runs these steps there. To print only
the hash, pipe the output through a JSON tool such as `jq`:
`... | jq -r 'select(.type == "result") | .image'`.

## 3. Render it again on one thread

```sh
cargo run --release -p lumen -- render --threads 1
```

Without `--out` nothing is written (`png` is `null`), but the hash is still printed. The
`result` line, exact this time, since one thread was asked for:

```text
{"schema":"lumen-message/1","type":"result","width":320,"height":180,"threads":1,"threads_asked":1,"band_rows":1,"rays":{"total":616658,"closest":406903,"shadow":209755},"image":"sha256:d6e4ff7d768e266a30e54a04d62f6a13aeeebd2f6f68f8783faaaff9c7f505a8","png":null}
```

It is the same hash. The first render used every core; this one used one. Every number that
decides a pixel is an integer computed by Bunny, and each pixel is computed by one worker on its
own, so neither the thread count nor the order the work happens in can change a byte.

## 4. Try another scene

```sh
cargo run --release -p lumen -- render --scene fixed-point --out fixed-point.png
```

Abridged as before, the `provenance` and `result` lines with a few of their members:

```text
{"schema":"lumen-message/1","type":"provenance","scene":"lumen-fixed-point-scene/2","integrator":"lumen-smooth-diffuse-path/1"}
{"schema":"lumen-message/1","type":"result","image":"sha256:857f44a50529d6f2656dd7b4279ec6b3aeb5a4e9c6a5c11575896de2e339a95b","png":{"path":"fixed-point.png","bytes":230699}}
```

Fixed Point is the Stanford bunny in sunglasses at a craps table, both dice showing four pips on
every face. `--scene canyon` is the third: craft flying along a fractal canyon, 566 005
triangles, which takes longer to build and to render. For a larger picture, add
`--width 1280 --height 720 --samples 64`: more pixels and more samples per pixel take longer and
give a different hash, the same one on every machine.

## With the container runner

If you have the maintainers' container runner, `devrun`, at `~/git/devcontainers/bin/devrun`,
`make demo` renders the three scenes at 1280 by 720 in the container, puts them in `out/` and
opens them; `make help` lists every target. It is a shortcut for maintainers, not needed for anything
above.

## What you learned

- `lumen render` builds a scene, renders it, prints its messages as JSON Lines and, with
  `--out`, writes a PNG.
- The `image` member of `result` names the picture exactly, and it does not depend on the
  thread count.
- A scene is chosen with `--scene`; size and samples change the picture and its hash.

## Next steps

- Every command, option and message: the [command reference](reference/cli.md).
- How the renderer works and why the hash is stable: [how Lumen renders](explanation.md).
- The scenes in detail: the [scene reference](reference/scenes.md).
- Using the library from Rust: the [library reference](reference/library.md).
