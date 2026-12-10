# Changelog

All notable changes to lumen are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and lumen uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Lumen has not been released, so this section is the net change from nothing: what exists at the
head of `main`, each part described as it now is. Things that were added and then changed or
removed before any release (the tile scheduler and `--tile`, the normal-colour view
`lumen-normal-shading/1`, reference scene versions 1 and 2, Fixed Point version 1, the interim
PLY reader `lumen-ascii-ply-q32.32/1`, the `lumen::cli` module, `RenderError::Shading`) are not
listed; their history is in `git log` and the pull requests named. Each issue named is where the
part was built.

### Added

- **The `lumen` command** ([reference](docs/reference/cli.md)). `lumen render` builds a built-in
  scene (`--scene reference|fixed-point`), renders it at `--width` by `--height` (each
  `1..=32768`, at most `2^27` pixels; default 320 by 180) with `--samples` (a power of two from 1
  to 1024, default 4) and `--seed` (`0..=4294967295`, default 0) on `--threads` (`1..=256`,
  default what the system reports) taking bands of `--band-rows` rows (default 1), prints a
  report (the render's provenance, the threads and band height, the rays, the image hash, the
  file and the wall-clock times) and, with `--out`, writes the PNG; `--stats` adds the scene, ray
  and run statistics. `lumen stats` prints a scene's statistics without rendering; `--help` and
  `--version` (with the Bunny commit). A refused command line or value exits 2 with a message
  (and the usage text, except for a size); anything that fails after that exits 1. Arguments
  are read as OS strings; every option also takes `--option=value`; a separate value that reads
  as an option is refused; leading zeros are decimal. `--out` is checked before the render and
  published atomically: a temporary file beside the destination, synced and renamed into place
  (the directory synced on Unix), so it holds the complete new PNG or what was there before;
  the temporary name keeps at most 32 bytes of the destination's, so any name the file system
  accepts publishes. (flyingrobots/lumen#2, #3, #4, #12, #15, #19, #28, #29, #54, #57, #159.)
- **The renderer.** Each sample is one diffuse path composed of Bunny's contracts with no
  arithmetic of Lumen's own: `lumen-diffuse-path/1` (a camera ray from `bunny-sobol-owen/1`
  pair 0, the nearest triangle, direct light from one directional light with a shadow ray from
  Bunny's start point, one cosine-weighted bounce from pair 1, a uniform sky, in the order of
  `bunny-diffuse-shading/1`), or `lumen-smooth-diffuse-path/1` for a scene with vertex normals
  (Bunny's `bunny-smooth-shading/1` at smooth triangles; ADR 0007). Pixels are the mean of a
  `PixelAccumulator`, toned by `bunny-tone-srgb/1` and written by `write_rgba8`. Queries use a
  binned-SAH tree in Bunny's compact layout, chosen by measurement.
  (flyingrobots/lumen#2, #3, #39.)
- **Three built-in scenes** ([reference](docs/reference/scenes.md)), entirely in Q32.32 integers:
  `lumen-reference-scene/4` (ground, wall, octahedron, a bumpy sphere and the Stanford bunny facing
  the camera, 31 511 triangles), `lumen-fixed-point-scene/2` (the full-resolution Stanford bunny,
  smooth shaded, in sunglasses at a craps table with two dice and the ON puck, 71 575 triangles) and
  `lumen-canyon-scene/1` (566 005 triangles: a terrain of 480 256 from the integer generator
  `lumen-canyon-heightfield/1`, specified exactly in `scenes::canyon::heightfield`, three craft of
  Lumen's own design, the full-resolution bunny on a ledge and a banded planet). `BuiltinScene` is
  their registry. The canyon's public helpers refuse what they cannot compute rather than wrap or
  panic (`HeightfieldSpec::bounds` and `centre_256` with `HeightfieldError`, `Rational::new` and
  `Pose::place` with `PoseError`). Both Stanford meshes are in `assets/stanford-bunny/` with their
  provenance, read by Bunny's ASCII PLY reader and placed exactly (`mesh`). (flyingrobots/lumen#2,
  #14, #15, #27, #39, #40, #160, #179.)
- **The PBR Stanford bunny asset** (`assets/stanford-bunny-pbr/`): a 5 696-triangle COLLADA
  model and its albedo, normal, roughness and metallic maps (17 333 859 bytes), byte for byte from
  the author's archive, with their source, CC BY 4.0 attribution and SHA-256 hashes. Nothing reads
  them yet. (flyingrobots/lumen#207.)
- **Rendering on all cores** (ADR 0003, which supersedes ADR 0001): row bands from `chunks_mut`
  handed out under one small lock, results returned through `join`, one shared atomic. The image
  and the ray count are the same at every thread count and band height; a failed render reports
  the raster-first failing pixel; a panic or a refused thread halts the other workers. Release
  builds use fat LTO and one codegen unit. (flyingrobots/lumen#4, #28, #56, #57.)
- **The library** ([reference](docs/reference/library.md)): the crate root is the API, with only
  `reference`, `scenes` and `mesh` as public modules (ADR 0002); the library reads no argument,
  file, clock or environment and starts threads only at the count it is given. Every refusal is
  a typed, `#[non_exhaustive]` error that carries what it saw and keeps its cause as `source()`.
  `PrimitiveIndex` names a triangle by its position, which breaks ties.
  (flyingrobots/lumen#19, #20, #21.)
- **`OwnedSceneSpec`**: a scene description that owns its buffers, so a function can build a
  scene's parts and return them. `OwnedSceneSpec::as_spec` borrows it as a `SceneSpec`, and
  `Scene::from_owned` builds from it exactly as `Scene::new` does from that borrow: the same
  checks, errors and content identity. (flyingrobots/lumen#74.)
- **Provenance and content identity**: `RenderProvenance`, thirteen fields from `scene` to
  `scene-content`, built from the scene; `Scene::content_id`, the SHA-256 of the canonical
  encoding `lumen-scene-content/2` of the scene's input (ADR 0005). Equal provenance means equal
  bytes for a scene rendered as its own tracer. (flyingrobots/lumen#19, #38, #39, #57.)
- **Statistics** (ADR 0008): `Scene::statistics` (triangles by material, bounds, the tree's
  shape, buffer sizes), ray statistics in every `Render` (`RayOutcomes`, `RayStatistics`), and
  run statistics on request (`render_traced_with_run`, `RunStatistics`), which cost a render
  that does not ask no counting work and nothing measured above the noise of 14 runs (about
  1 to 2 %); and traversal statistics on request
  (`render_traced_with_traversal` through `CountingTracer`, which returns Bunny's
  `TraversalCounts` with each answer): `TraversalStatistics` per kind of ray, sums and maxima,
  the same at every schedule, which `render --stats` prints as `traversal.` lines
  (`docs/measurements/2026-11-14-traversal-cost.md` has them for the three scenes). A render
  with `--stats` takes about a tenth longer than a plain one (+10 to 11 %, measured with the
  traversal counting; +2.5 % before it); a render without it pays nothing.
  (flyingrobots/lumen#29.)
- **Debug views** ([reference](docs/reference/cli.md#debug-views), ADR 0010): `lumen render --view
  NAME` and `render_view` draw, through the same scheduler as the lit image, `normals`
  (`lumen-view-normals/1`: the first hit's geometric normal as colour, back faces at half
  amplitude, misses black), `shading-normals` (`lumen-view-shading-normals/1`: Bunny's
  `smooth_normal` of a triangle's vertex normals at the hit), `depth` (grey by the first hit's
  distance over the scene's own range), `primitive-id` and `material-id` (a stable colour per
  triangle or material from Bunny's `bunny-sample-hash/1`), `wireframe` (edges where the hit's
  smallest exact barycentric weight is below 1/32), `bvh-cost` (the camera ray's box tests plus
  primitive tests from Bunny's counted search, through a fixed heat ramp); each one ray through
  each pixel's centre, so `--samples 1` only and no `--stats`. `RenderProvenance::with_view`
  records a view as the `integrator`; `lit`, the default, is `render_scheduled` itself, its bytes
  and provenance unchanged. `Scene` gains `bounds` and `material_index`. Golden hashes for every
  built-in scene; `make views`. (Part of flyingrobots/lumen#16.)
- **The image hash and the PNG**: `sha256:` and the lowercase hex SHA-256 of the raw RGBA8 bytes
  (ADR 0009), with Lumen's own SHA-256; a PNG encoder with stored deflate blocks, whose bytes are
  a fixed function of the pixels (`write_png`, `png_len`). (flyingrobots/lumen#2.)
- **Image decoding, `lumen-image`** (ADR 0012): a workspace crate with no dependency and no
  float, inside the deterministic core, that `lumen` depends on. `inflate_zlib` and
  `inflate_zlib_chunks` (a stream split across slices, as PNG's `IDAT` chunks split it)
  decompress a zlib stream (RFC 1950 and 1951: stored, fixed- and dynamic-Huffman blocks, the
  Adler-32 check) into at most the caller's `OutputLimit`, never allocating past it, and refuse
  every malformed stream with a typed `InflateError` and its byte offset; `INFLATE_ID` is
  `lumen-zlib-inflate/1`. Tested against a committed corpus of 22 streams from an independent
  encoder, every truncation and header corruption, and streams built bit by bit for each
  refusal. (flyingrobots/lumen#195.)
- **JPEG decoding arithmetic, `lumen-jpeg-decode/1`** (`JPEG_DECODE_ID`): the integer rules the
  baseline JPEG decoder will use where the standard leaves the pixels open: libjpeg's "islow"
  inverse DCT, the triangle-filter chroma upsampling for 4:2:2 and 4:2:0, and JFIF's YCbCr to RGB
  in 16-bit fixed point. The inverse DCT meets IEEE 1180-1990's accuracy bounds against an exact
  reference. Not yet reachable from a file: the marker parser and entropy decoder follow. (Part
  of flyingrobots/lumen#197.)
- **Tests**: hand-derived radiance, shadows against exact geometry, every ray and every sample
  against brute force and an independent composition, order independence, counts against
  oracles other than the counting code, golden image hashes and content digests (one value for
  every platform), simulated hand-out orders, generated tests from a seeded generator, and the
  documentation's own checks (the command reference against the program, the library reference
  against the crate root, the tutorial by running it). The golden tests check `BUNNY_REV`
  against one constant, `GOLDEN_BUNNY_REV`, so a pin move is acknowledged in one place. Each integration test file states its size
  class. (flyingrobots/lumen#3, #4, #14, #24, #25, #55, #57, #162.)
- **CI**: the determinism matrix (`Determinism / ...` on x86-64 and aarch64 Linux, aarch64
  macOS, x86-64 Windows and `wasm32-wasip1` under Node, each in both profiles; ADR 0004), `fmt,
  clippy`, and `Gates / cargo-deny` (no registry crate, Bunny's repository only, pinned by
  `rev`), `Gates / cargo-audit`, `Gates / file length`, `Gates / nondeterminism`,
  `Gates / doc links` and `Signal / coverage`. The WebAssembly job runs the library's unit
  tests, `tests/render.rs`, `library.rs`, `fixed_point/`, `generated.rs`, `smooth.rs` and
  `statistics.rs`, and the canyon's golden test on its own; the tests that start threads or
  processes run on the native jobs only. A pull request that changes only `.gitignore` files
  builds and tests nothing, since git reads them for untracked files alone, and its required
  checks still report
  ([CONTRIBUTING](CONTRIBUTING.md#a-change-that-cannot-affect-the-build)).
  (flyingrobots/lumen#23, #25, #163; pull request #278.)
- **Nondeterminism bans** (ADR 0006): `clippy.toml` bans the clock, sleeping, the core count,
  thread spawning, hash maps, every stable item of `std::env`, `fs`, `process` and `net`, floats
  (also as `c_double` and `c_float` of `core::ffi` and `std::os::raw`; the scan also names `f16`
  and `f128`), `Duration`'s float methods and Bunny's float bridge (`bunny_num::is_finite` included), each
  under an Echo rule ID; `xtask
  clippy-bans` checks on a seeded fixture that every ban resolves and fires and that the std item
  list (`xtask/bans/std-items.txt`, from the toolchain's documentation) is complete; the token
  scan (`xtask nondeterminism`) covers what Clippy cannot see, over the deterministic core found
  by following the module tree, resolving aliases across files (`extern crate std as host`, a
  `pub use std as x` reached from another file) and refusing a glob import of a std module or a
  std path built from a macro metavariable (`hidden-path`); it fails every lint attribute that
  would silence a ban. The scan refuses std values that depend on the host, the schedule or
  addresses, as ten rules: `thread::current` and `ThreadId` (`thread-identity`), `thread_local!`
  and every `static` item (`shared-state`), pointer addresses (`addr`, `expose_provenance`,
  `align_offset`, `is_aligned`, pointer-to-integer casts, `{:p}`, `std::backtrace`; `address`),
  `io::stdin`/`stdout`/`stderr`, `IsTerminal` and the print macros (`host-io`), all of `std::os`
  (`std-os`), `is_*_feature_detected!` and `std::arch` (`host-cpu`), `cfg!`, `#[cfg]` and
  `cfg_attr` on anything but `test`, `feature`, `doc` and `doctest` (`platform-branch`), `file!`
  and `panic::Location` (`source-path`), `DefaultHasher`, `SipHasher` and
  `collections::hash_map` (`std-hasher`), and `TypeId` and `type_name` (`type-identity`); its
  rule tables are in `xtask/src/nondeterminism/rules.rs`. `clippy.toml` also bans
  `thread::current`, `Thread`, `ThreadId`, `thread_local!`, `LocalKey`, `panic::set_hook` and
  `take_hook`, `io::stdin`/`stdout`/`stderr`/`pipe` with their types and `IsTerminal`,
  `DefaultHasher`, `SipHasher`, `TypeId`, `type_name`, `type_name_of_val` and `panic::Location`,
  each used by the fixture; the std item list holds every top-level module and root macro of std
  and the items of `std::io`, `hash`, `any` and `panic`, each module and macro is decided, an
  undecided one fails `xtask clippy-bans`, and a decision left to the scan is checked against
  the scan's own tables. A test fails when a rule ID of the scan is reported by no seeded form
  (rules only Clippy or `cargo-deny` enforce are listed in `VOCABULARY_ONLY`), and the scan's
  tables and fixture lists in `xtask` are slices, so adding a form edits no length. The
  scan also checks the workspace boundary from `cargo metadata`: every deterministic crate's
  library is core and must deny float arithmetic; a member neither reached by `lumen` nor
  classified as tooling, a path dependency outside the workspace, a dependency from anywhere but
  Bunny's repository at a full commit, a build script or procedural macro in a deterministic
  crate, a member's own lint levels, a `[patch]` or `[replace]`, and any `.cargo/config` fail.
  (flyingrobots/lumen#17, #115, #119, #120, #155, #156, #157, #158.)
- **Repository tooling**: `xtask` (`file-length`, `nondeterminism`, `clippy-bans`, `std-items`,
  `doc-links`) and a `Makefile` (`make demo`, `reference`, `fixed-point`, `4k`,
  `4k-fixed-point`, `canyon`, `4k-canyon`, `test`, `nondeterminism`, `clippy-bans`,
  `doc-links`, `help`) over the container runner. (flyingrobots/lumen#17, #23, #25, #40, #104,
  #115.)
- **All graphics in Bunny, decided** ([ADR 0016](docs/adr/0016-graphics-in-bunny.md)): Bunny
  defines reusable graphics evaluation, integrators included; Lumen supplies inputs, selects
  contracts, schedules work and records results. Debug views and image decoding stay in Lumen.
  Nothing is built yet: the diffuse integrators are still Lumen's. (flyingrobots/lumen#275.)
- **The command's interface, decided** ([ADR 0015](docs/adr/0015-command-interface.md)): a job
  file in, an output directory, versioned JSON Lines on standard output and on standard error, and
  published JSON Schemas; the key-value report is to be retired. Nothing is built yet.
  (flyingrobots/lumen#218; built by #219 to #222.)
- **Documentation**: the README as a short router, opening with a rendered picture of the reference
  scene and showing Fixed Point and the canyon beside the command and image hash of each (three
  1280 by 720, 64 samples per pixel renders in `docs/images/`, lossless re-encodings of the PNGs
  `lumen` writes, 2.98 MB in all, kept out of every Git filter by `.gitattributes`), a
  [tutorial](docs/tutorial.md), the command, library and scene references, an
  [explanation](docs/explanation.md) ending in a requirement-to-evidence map, a how-to for
  measuring render time, a [contributor guide](CONTRIBUTING.md), an [index](docs/README.md), ADRs
  0001 to 0009 and dated measurement records in `docs/measurements/`. (flyingrobots/lumen#5, #25,
  #39, #40, #57, #180.)
- **ADR 0012** ([image decoding](docs/adr/0012-image-decoding.md)): PNG and JPEG are decoded by
  Lumen's own float-free code in a dependency-free `lumen-image` crate, with the supported and
  refused features of each format stated. The crate is built by #195 to #199.
  (flyingrobots/lumen#184.)
- **ADR 0011** records that arithmetic for analytic shapes, point lights and the thin lens is
  versioned Bunny contracts, and that Lumen owns the scene model. (flyingrobots/lumen#183.)
- **Dependencies**: Bunny's `bunny-num`, `bunny-linalg`, `bunny-geom`, `bunny-query`,
  `bunny-broadphase`, `bunny-optics` and `bunny-codec` (default features off), version 0.7.1,
  as git dependencies pinned to `2cd551e248d55407a8f27e84dcb26d1b1d8768bd` (`BUNNY_REV`, checked
  against `Cargo.lock` by a test); no crates.io crate. Dependencies build with `opt-level = 2`
  in the dev and test profiles.
