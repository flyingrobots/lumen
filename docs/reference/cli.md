# The `lumen` command

Reference for every command and option of `lumen`, what it prints and how it exits. To render a
first image step by step, see the [tutorial](../tutorial.md); for how the
renderer works, see [how Lumen renders](../explanation.md).

`lumen` is the crate's binary. From a checkout, run it through Cargo, for example
`cargo run --release -p lumen -- render --out image.png`, or build it once with
`cargo build --release` and run `target/release/lumen`. The examples below write `lumen` for
either.

Everything `lumen` writes to standard output is JSON Lines: one JSON object per line, each a
message of the schema `lumen-message/1` ([below](#standard-output-lumen-message1)). Errors are
still plain text on standard error ([exit status and errors](#exit-status-and-errors)).

## Synopsis

`lumen --help` prints a `help` message whose `usage` member is this text, which is the
authority for the option list; a test (`the_command_reference_holds_the_usage_text`) fails if
this page and the program disagree:

```text
usage: lumen render [--scene NAME] [--out FILE] [--width W] [--height H] [--samples N] [--seed S]
                    [--threads T] [--band-rows R] [--view NAME] [--stats]
       lumen stats [--scene NAME]
       lumen --help | --version

Renders one of lumen's built-in scenes (reference, the default, fixed-point or canyon) on T threads,
each taking bands of R whole rows, with N samples per pixel of a diffuse path (a shadow-casting
sun, a uniform sky and one bounce), writes it to a PNG file if --out is given, and prints its
provenance, its result (the image hash, SHA-256 of the raw RGBA8 bytes) and its timings. The
image is the same for every thread count and band height. --stats adds the scene's statistics
and what the rays found (see docs/reference/cli.md). `lumen stats` builds the scene, renders
nothing and prints what it holds: triangles by material, bounds, lights, camera, the shape of
its tree and its memory.
Standard output is JSON Lines: each line is one JSON object of lumen-message/1, this text
included.
--view NAME renders a debug view instead of the lit image: lit (the default), normals (the
first hit's geometric normal as colour, back faces dimmer), shading-normals (the interpolated
vertex normal where a triangle has them), depth (near white to far dark grey), primitive-id or
material-id (a colour per triangle or per material), wireframe (triangle edges) or bvh-cost (the
camera ray's box and triangle tests as heat); a debug view is one ray through each pixel's
centre, so it takes --samples 1 only (the default for it), and --stats is for the lit image.
Scenes (--scene NAME): reference, fixed-point (the Stanford bunny in sunglasses at a craps table),
canyon (craft flying along a fractal canyon under a banded planet).
Defaults: --scene reference --width 320 --height 180 --samples 4 --seed 0 --band-rows 1, and as
many threads as the system reports available.
Width and height are 1..=32768 each, with at most 134217728 (2^27) pixels in all.
Samples per pixel are a power of two from 1 to 1024; the seed is 0..=4294967295.
Threads are 1..=256; band rows are at least 1.
```

## Commands

### `lumen render`

Builds a built-in scene, renders it, prints its [`provenance`](#provenance), then its
[`result`](#result) and [`timings`](#timings), and, with `--out`, writes the image as a PNG file.
Without `--out` nothing is written and `result.png` is `null`: the hash and the times are the
whole result. With `--stats` the four [statistics messages](#statistics) follow.

### `lumen stats`

Builds a built-in scene and prints one [`scene_statistics`](#scene_statistics) message without
rendering. It takes only `--scene` (or `--scene=NAME`) and `--help`.

### `lumen --help`, `-h`, `help`

Prints one [`help`](#help-and-version) message, whose `usage` member is the usage text above, and
exits 0. `--help` or `-h` after `render` or `stats` does the same.

### `lumen --version`, `-V`

Prints one [`version`](#help-and-version) message, with the package version and the Bunny commit
the binary was built against (`BUNNY_REV`), and exits 0.

## Options of `lumen render`

| Option | Value | Default | Refused |
| --- | --- | --- | --- |
| `--scene NAME` | `reference` (`lumen-reference-scene/4`), `fixed-point` (`lumen-fixed-point-scene/2`) or `canyon` (`lumen-canyon-scene/1`); see [the scenes](scenes.md) | `reference` | any other name: exit 2, the message lists the scenes |
| `--out FILE` | the PNG file to write; any path, kept byte for byte if it is not Unicode | none: nothing is written | a destination that cannot be written: exit 1, before the render ([below](#the-output-file)) |
| `--width W` | the width in pixels, `1..=32768` (the limit of Bunny's camera), with at most `2^27` pixels in all (a 512 MiB RGBA8 buffer, enough for 16K at 15360 by 8640) | 320 | 0, more than 32768, or too many pixels with the height: exit 2 |
| `--height H` | the height in pixels, on the same terms | 180 | as for the width |
| `--samples N` | samples per pixel, a power of two from 1 to 1024: Bunny's sampler states its stratification for aligned power-of-two blocks of samples, and its accumulator takes at most 1024 | 4 | 0, not a power of two, above 1024: exit 2 |
| `--seed S` | the sampler's seed, `0..=4294967295`, the domain of Geordi's render settings | 0 | anything else: exit 2 |
| `--threads T` | worker threads, `1..=256`; the image does not depend on it | what `std::thread::available_parallelism` reports (inside a container, its CPU limit), within `1..=256` | 0 or more than 256: exit 2 |
| `--band-rows R` | the whole image rows a worker takes at a time, at least 1; the image does not depend on it | 1 | 0: exit 2 |
| `--view NAME` | what to draw: `lit`, the lit image, or a [debug view](#debug-views) | `lit` | an unknown name (the message lists the views), `--samples` other than 1 with a debug view, or `--stats` with one: exit 2 |
| `--stats` | a flag: add the four [statistics messages](#statistics) after the render's own | off | given twice, or with a debug view: exit 2 |

There is no `--tile` option any more; it is refused as unknown. Each option may be given once;
a repeated option is refused with exit status 2.

### Option values

Each value is the next argument or, for any option, part of the same argument
after an equals sign (`--out=FILE`, `--width=96`); only the first `=` splits, so `--out=a=b` names
`a=b`. A separate value that starts with `-`, has more after it and is not a negative number is
read as an option and refused with status 2 (`--out --width` is an error, not a file called
`--width`), the rule of `clap` and `argparse`; to use such a value, write `--out=--width`. A lone
`-` and a negative number such as `-3` are values (the latter is then refused as a number where a
number is needed). `--` is not an option: lumen has no positional arguments for it to separate.
The `=` form needs an argument that is valid Unicode; a non-Unicode path is passed as a separate
argument. Numbers are decimal digits with no sign, space or underscore; leading zeros are
accepted for every numeric option and change nothing (`--width 000096` is 96, never octal, and
`provenance` says `"width":96`), because a refusal would only reject a value whose meaning is clear.
Arguments are read as OS strings, so an output path that is not valid Unicode is
used as given; a non-Unicode number or option is refused like any other bad argument.

## Debug views

`lumen render --view NAME` draws a debug view of the scene instead of the lit image, through the
same threads and bands, so a view is the same bytes at every thread count and band height.
[ADR 0010](../adr/0010-debug-views.md) records the design.

| View | Identity | Pixel |
| --- | --- | --- |
| `lit` (default) | the scene's integrator | the lit image, exactly as without `--view` |
| `normals` | `lumen-view-normals/1` | the first hit's geometric normal `(x, y, z)` as `128 + round(127 * (x, y, z))` on a front face and `128 + round(63 * (x, y, z))` on a back face (dimmer and greyer); black where the ray hits nothing |
| `shading-normals` | `lumen-view-shading-normals/1` | the same map of the interpolated vertex normal (Bunny's `smooth_normal`) on a triangle with all three vertex normals, and of the geometric normal elsewhere; magenta where the vertex normals cancel |
| `depth` | `lumen-view-depth/1` | the first hit's distance as grey, `255 - floor(239 * d / R)`, from white at the eye to grey 16 at `R` and beyond; `R` is the largest one-axis distance from the eye to a corner of the scene's box |
| `primitive-id` | `lumen-view-primitive-id/1` | a colour per triangle: the low three bytes of Bunny's `bunny-sample-hash/1` of its index, each `32 + byte * 224 / 256` |
| `material-id` | `lumen-view-material-id/1` | a colour per material, the same way from the triangle's material index under another seed |
| `wireframe` | `lumen-view-wireframe/1` | white where the hit's smallest barycentric weight (from Bunny's exact numerators) is below 1/32, dark grey `(64, 64, 64)` inside a triangle |
| `bvh-cost` | `lumen-view-bvh-cost/1` | the camera ray's box tests plus primitive tests (Bunny's counted search), sky rays included, through a heat ramp: black, blue at 128, red at 256, yellow at 384, white at 512 and above |

A debug view traces one ray through each pixel's centre, so it takes `--samples 1` only (its
default) and does not depend on `--seed`; `--stats`, which describes the lit image's paths, is
refused with one. In its [`provenance`](#provenance), `integrator` is the view's identity,
`shading` the Bunny contracts it uses (`none` for every first-hit view but `shading-normals`),
`samples` 1 and `bounces` 0; every other member is as for the lit image. `make views` renders every debug view of every built-in scene into
`out/views/` (`VIEWS=` chooses).

## Standard output: `lumen-message/1`

Every line `lumen` writes to standard output is one JSON object, and nothing else is written
there, for every command that exits 0. Each object carries `"schema": "lumen-message/1"` and a
`type`; [ADR 0015](../adr/0015-command-interface.md) records the design. The schema is
committed as
[`schemas/lumen-message-1.schema.json`](../../schemas/lumen-message-1.schema.json), and the
tests check every line every test run prints against it, with a JSON parser and a schema
validator of their own that share no code with the command's writer.

- **Each line is flushed when it is written**: a render prints `provenance` when it starts, and
  `result` and `timings` when it finishes, so a long render shows that it has started.
- **Every number is an integer.** No float is written anywhere: times are whole microseconds,
  rounded down; no rate and no mean is printed (a mean is its total and its count, and a program
  divides); a fixed-point value is a string, in decimal with six places from its exact raw
  integer, rounded to nearest with ties away from zero.
- **Strings are UTF-8**, with `"`, `\` and the control characters U+0000 to U+001F escaped as
  RFC 8259 requires. A path that is not valid Unicode is written in its lossy form (each
  invalid sequence as U+FFFD).
- **Members keep their order**, the order of the tables below, though a consumer should look
  them up by name.
- **The version rule.** Within `lumen-message/1` a member or a message type may be added, and
  none is removed, renamed or retyped; anything else is `lumen-message/2`. A consumer ignores a
  member it does not know, and a whole line whose `type` it does not know.
- **Information only**: a time, or a count that depends on timing (which worker took which
  band), differs from run to run. The schema says so in its description, and no test compares
  it between runs. Every other value is a function of the command line, and the `memory` byte
  counts also of the build's type sizes.

`lumen render` prints, in this order:

| `type` | When | Holds |
| --- | --- | --- |
| [`provenance`](#provenance) | when the render starts | the facts that decide the image |
| [`result`](#result) | when it finishes | the schedule, the rays, the image hash and the file |
| [`timings`](#timings) | then | each part's wall-clock time |
| [`scene_statistics`](#scene_statistics) | with `--stats` | what the scene holds |
| [`ray_statistics`](#ray_statistics) | with `--stats` | what the rays found |
| [`traversal_statistics`](#traversal_statistics) | with `--stats` | what Bunny's traversals did |
| [`run_statistics`](#run_statistics) | with `--stats`, last | how the work was spread over the workers |

For example, with the defaults and `--out first.png`, on a machine with four threads (the
`threads` members and the `timings` differ from machine to machine and run to run; every other
value is exact):

```text
{"schema":"lumen-message/1","type":"provenance","scene":"lumen-reference-scene/4","integrator":"lumen-diffuse-path/1","shading":"bunny-diffuse-shading/1","sampler":"bunny-sobol-owen/1","tone":"bunny-tone-srgb/1","encoding":"bunny-rgba8-opaque/1","bunny":"2cd551e248d55407a8f27e84dcb26d1b1d8768bd","width":320,"height":180,"pixels":57600,"samples":4,"seed":0,"bounces":1,"scene_content":"sha256:f2405288d483691cd3ec16ac2c96de641ea24d26ced3febc1f44c3a13feb3594"}
{"schema":"lumen-message/1","type":"result","width":320,"height":180,"threads":4,"threads_asked":4,"band_rows":1,"rays":{"total":616658,"closest":406903,"shadow":209755},"image":"sha256:d6e4ff7d768e266a30e54a04d62f6a13aeeebd2f6f68f8783faaaff9c7f505a8","png":{"path":"first.png","bytes":230699}}
{"schema":"lumen-message/1","type":"timings","scene_us":2334008,"render_us":5849162,"hash_us":63503,"png_us":47656,"total_us":8294331}
```

A person reads one member with any JSON tool, for example
`lumen render --out first.png | jq -r 'select(.type == "result") | .image'`.

### `provenance`

The render's provenance, `RenderProvenance::fields()` in its order, each field's name with `-`
written as `_`, and the size as two members:

| Member | Value |
| --- | --- |
| `scene` | the scene's identity, such as `lumen-reference-scene/4` (`null` for a scene given no name, which the command never prints) |
| `integrator` | the integrator, or a [debug view](#debug-views)'s identity |
| `shading`, `sampler`, `tone`, `encoding` | the Bunny contracts that decide a pixel; `shading` is `none` for a debug view that uses none |
| `bunny` | the Bunny commit, `BUNNY_REV`: 40 lowercase hex digits |
| `width`, `height`, `pixels` | the size, and width times height |
| `samples`, `seed`, `bounces` | the settings: samples per pixel, the sampler's seed, and the bounces per path (1 for the lit image, 0 for a debug view) |
| `scene_content` | the scene's content identity (ADR 0005), `sha256:` and 64 lowercase hex digits |

### `result`

| Member | Value |
| --- | --- |
| `width`, `height` | the size |
| `threads` | the workers that rendered: never more than there are bands |
| `threads_asked` | `--threads`, or the default |
| `band_rows` | `--band-rows` |
| `rays` | an object: `total`, every ray traced; `closest`, the closest-hit queries (camera and bounce rays); `shadow`, the any-hit queries (shadow rays). It does not depend on the threads or the band height |
| `image` | `sha256:` and the lowercase hex SHA-256 of the raw RGBA8 bytes, the image hash |
| `png` | `null` without `--out`; otherwise an object: `path`, the path as given, and `bytes`, the bytes written to the file, counted as the file accepted them (the command checks that this is the PNG's length and fails if it is not) |

The PNG is uncompressed, so it is about four bytes per pixel: 230 699 bytes at the default
320 by 180, 922 266 bytes at 640 by 360, and 33 188 430 bytes (about 33 MB) at 3840 by 2160.

### `timings`

Each part's wall-clock time, from a monotonic clock, in whole microseconds rounded down, and
information only: `scene_us` (building the scene and checking `--out`), `render_us`, `hash_us`,
`png_us` (writing the file; 0 without `--out`) and `total_us`, the whole command after argument
parsing. The parts are consecutive, so they add up to `total_us` less at most 3 microseconds of
rounding. None of these reaches the image. Rates are not printed: the rays per second are
`result.rays.total` over `render_us`, and they use wall time, so they are not CPU time per ray.

### `help` and `version`

`help` has one member, `usage`, the [usage text](#synopsis) as one string, its line ends written
`\n`. `version` has `lumen`, the package version, and `bunny`, the Bunny commit:

```text
{"schema":"lumen-message/1","type":"version","lumen":"0.1.0","bunny":"2cd551e248d55407a8f27e84dcb26d1b1d8768bd"}
```

To read the usage text as text: `lumen --help | jq -r .usage`.

## The output file

`--out FILE` is checked before the render starts: a destination that cannot be written (its
directory is missing or not writable, it is a directory or a link to one, it is a read-only file,
it has no file name) is refused with status 1 and a message that names the path, without computing a
pixel and without leaving anything behind.

The PNG is then written to a temporary file in the destination's directory,
`.PREFIX.lumen-PID-N.tmp` (created exclusively, so it never replaces another file and two runs
never share one), flushed,
`sync_all`ed and renamed over the destination. If any step fails the temporary file is removed and
the destination is exactly as it was: a failed write (a full disk, a size limit) no longer leaves a
truncated file or destroys the one that was there. A temporary file that cannot be removed is
named in the error. `PREFIX` is the destination's file name cut to at most 32 bytes at a
character boundary, so the temporary name is at most 57 bytes whatever the destination's length:
any destination name the file system accepts, up to the 255 bytes of ext4, APFS and NTFS, can be
published. What remains is the whole path's limit: when the destination's name is shorter than
the temporary one, a path within that difference of the system's limit (4 096 bytes on Linux) is
refused before rendering, though the destination itself could be created. So `--out` names
either the complete new PNG or what it was before, whether the render or the write fails.

> Caution: `--out` replaces an existing file at that path without asking.

- Durability: on Unix the directory is synced after the rename, so the new name survives a crash;
  if that sync fails the error says the file was written but its directory could not be synced (the
  destination holds the new image). On Windows the standard library cannot sync a directory and
  none is attempted; the replacement itself is a single rename.
- An existing regular file is replaced by a new one: it gets the default mode for new files, not
  the old file's mode, owner or hard links. A read-only file is refused rather than replaced.
- A symbolic link is replaced itself; the file it pointed to is not written (this differs from
  writing through the link). A link to a directory is refused like a directory; a dangling link is
  replaced.
- A device, pipe or socket (`--out /dev/null`) is written in place, without a temporary file or
  a sync, since replacing it would destroy the node.
- The rename needs write permission on the directory, not on the old file.

## Exit status and errors

| Status | When |
| --- | --- |
| 0 | the command did what it was asked |
| 2 | the command line was refused: an unknown command or option, a missing, repeated or option-looking value, a number that is not a decimal `u32`, and every refused value (a size, samples, threads, band rows, a scene). The message is followed by the usage text, except for a refused size |
| 1 | anything that fails once the arguments are accepted: the scene could not be built, the destination was refused or could not be written, the render failed, the statistics could not be read or contradict the render, standard output could not be written |

Every failure prints one message to standard error, after `lumen: `. The message keeps the
library's or the system's error text, for example
`lumen: /no/such/dir/x.png: No such file or directory (os error 2)` for an output file in a
missing directory (the operating system's text varies by platform).

## Statistics

`lumen stats [--scene NAME]` builds a scene and prints one `scene_statistics` message, without
rendering:

```sh
lumen stats --scene reference
```

`lumen render ... --stats` prints its own three messages unchanged, then `scene_statistics`
(the same message `lumen stats` prints for the scene), `ray_statistics`, `traversal_statistics`
and `run_statistics`. Without `--stats` the render prints its three messages alone and does no
counting work. Expect a render with `--stats` to take about a tenth longer (+10 to 11 % measured
on the reference scene at 1280 by 720; [ADR 0008](../adr/0008-statistics.md), "Traversal
statistics"). The command first checks the ray statistics against the size and settings (one
record per pixel, `--samples` samples per pixel, exactly one camera ray per sample, at most four
rays per sample) and fails with exit code 1 if they disagree, which no render the library
produced does.

The library computes the counts (`Scene::statistics()`, a `SceneStatistics`, described in the
[library reference](library.md#a-scene-can-be-counted)) and the command formats them; nothing is
counted while a ray is traced, and nothing in the scene changes.
[ADR 0008](../adr/0008-statistics.md) records what is counted and why it cannot change a pixel.
Every value is a function of the scene (and, for the ray and traversal messages, the size and
the settings), the same at every thread count and band height, except the `memory` byte counts,
which depend on this build's type sizes, and each worker's record in `run_statistics`. A test
(`every_printed_member_is_in_the_command_reference`) fails if the command prints a member the
tables below do not name.

### `scene_statistics`

| Member | Value |
| --- | --- |
| `scene`, `scene_content`, `integrator` | the scene's name, its content identity and its integrator, as in `provenance` |
| `triangles` | every triangle, zero-area ones included |
| `vertices` | three per triangle: lumen's triangles hold their own vertices and share none |
| `triangles_smooth` | triangles with at least one vertex normal, which `lumen-smooth-diffuse-path/1` shades smooth |
| `triangles_zero_area` | triangles of zero area: kept, never hit |
| `material_triangles` | one count per material in the table, used or not: the triangles naming it; they sum to `triangles` |
| `material_albedo` | one entry per material: its red, green and blue reflectance |
| `bounds_min`, `bounds_max` | the corners of the box around every triangle (the tree's root box), each `[x, y, z]` |
| `light` | an object: `light.sun` and `light.sky` |
| `light.sun` | `null` for a scene without a sun; otherwise an object of `light.sun.toward` (the direction to the sun) and `light.sun.irradiance` (per channel) |
| `light.sky` | the sky's radiance per channel |
| `camera` | an object: `camera.position`, `camera.look`, `camera.up` and `camera.tan_half_fov`, the camera placement as given |
| `tree` | an object holding the members below |
| `tree.builder`, `tree.layout` | `bunny_broadphase::build_bvh_sah` and `bunny_broadphase::compact_bvh`, at the Bunny commit of `lumen --version` |
| `tree.nodes` | every node of Bunny's tree, interior and leaf: `2 * leaves - 1`, at most `2 * triangles - 1` |
| `tree.interior_nodes`, `tree.leaves` | the two kinds; the compact layout stores one node per interior node and keeps leaves in their parent |
| `tree.leaf_depth_max` | the deepest leaf, the root being at depth 0; at most 60 (Bunny's `SAH_MAX_DEPTH`) |
| `tree.leaf_depth_total` | the sum of every leaf's depth; the mean depth is this over `tree.leaves` |
| `tree.leaf_triangles` | the triangles of every leaf, summed: each triangle is in one leaf, so this is `triangles` |
| `tree.leaf_triangles_min`, `tree.leaf_triangles_max` | the fewest and most triangles in a leaf |
| `tree.leaf_sizes` | five counts: leaves of 1, 2, 3 and 4 triangles, and of more (only at the depth cap) |
| `memory` | information only, a fact about this build: an object of each buffer's length times its element size, which depends on the target's pointer width (the values below are those of 64-bit targets) |
| `memory.triangles_bytes`, `memory.surfaces_bytes` | Bunny's `TraceTriangle`s, and the `Option<TriangleSurface>`s |
| `memory.vertex_normals_bytes`, `memory.material_indices_bytes`, `memory.materials_bytes` | the vertex normals, each triangle's material index, and the material table |
| `memory.tree_nodes_bytes`, `memory.tree_primitive_indices_bytes` | the compact nodes, and the leaves' triangle indices |
| `memory.total_bytes` | their sum |

Not counted in `memory`: the `Scene` value and its vectors' headers, spare capacity, the
allocator's overhead, the buffers dropped after the build (the boxes and the uncompacted tree of
`2 * triangles` nodes) and what a render allocates. For the reference scene (`lumen stats`, one
line, shown here broken at its top-level members):

```text
{"schema":"lumen-message/1","type":"scene_statistics","scene":"lumen-reference-scene/4","scene_content":"sha256:f2405288d483691cd3ec16ac2c96de641ea24d26ced3febc1f44c3a13feb3594","integrator":"lumen-diffuse-path/1",
"triangles":31511,"vertices":94533,"triangles_smooth":0,"triangles_zero_area":0,"material_triangles":[2,2,8,27648,3851],
"material_albedo":[["0.585938","0.566406","0.527344"],["0.683594","0.644531","0.566406"],["0.195313","0.371094","0.781250"],["0.800781","0.234375","0.175781"],["0.273438","0.644531","0.332031"]],
"bounds_min":["-16.000000","-1.125000","-16.000000"],"bounds_max":["16.000000","2.000000","16.000000"],
"light":{"sun":{"toward":["0.500000","0.312500","1.000000"],"irradiance":["4.000000","3.789063","3.515625"]},"sky":["0.250000","0.332031","0.468750"]},
"camera":{"position":["-1.000000","2.000000","5.000000"],"look":["0.187500","-0.375000","-1.000000"],"up":["0.000000","1.000000","0.000000"],"tan_half_fov":"0.500000"},
"tree":{"builder":"bunny_broadphase::build_bvh_sah","layout":"bunny_broadphase::compact_bvh","nodes":33197,"interior_nodes":16598,"leaves":16599,"leaf_depth_max":20,"leaf_depth_total":270493,"leaf_triangles":31511,"leaf_triangles_min":1,"leaf_triangles_max":4,"leaf_sizes":[2830,12759,877,133,0]},
"memory":{"triangles_bytes":2268792,"surfaces_bytes":7058464,"vertex_normals_bytes":0,"material_indices_bytes":126044,"materials_bytes":120,"tree_nodes_bytes":1858976,"tree_primitive_indices_bytes":126044,"total_bytes":11438440}}
```

### `ray_statistics`

What the rays found, each a function of the scene, the size and the settings:

| Member | Value |
| --- | --- |
| `camera`, `camera_hits`, `camera_misses` | camera rays traced, and those that hit a triangle or left the scene: exactly one per sample |
| `bounce`, `bounce_hits`, `bounce_misses` | bounce rays traced, one at each camera hit unless rejected, and their hits and misses |
| `bounce_rejected` | bounces Bunny's smooth shading rejected as below the surface: no ray traced, so not in `bounce` |
| `shadow`, `shadow_occluded`, `shadow_unoccluded` | shadow rays traced at camera and bounce hits, and those that met a triangle (the sun blocked) or nothing |
| `total` | every ray: `result.rays.total` |
| `pixels`, `samples_per_pixel`, `samples` | pixels rendered, samples asked for per pixel, and samples traced in all |
| `per_pixel_min`, `per_pixel_max` | the fewest and most rays any one pixel traced; the mean is `total` over `pixels` |

### `traversal_statistics`

What Bunny's traversals did, from `render_traced_with_traversal`: one object for each kind of
ray, `camera`, `bounce` (closest-hit searches) and `shadow` (any-hit searches, which stop at the
first hit), holding the counts of Bunny's `TraversalCounts` for every ray of that kind. Each is a
sum or a maximum over rays, so it is the same at every thread count and band height; the image,
`result` and `ray_statistics` are the same as without counting.

| Member of `KIND` | Value |
| --- | --- |
| `COUNTER` | the counter summed over the kind's rays; the mean per ray is this over `ray_statistics.KIND`. `COUNTER` is `box_tests` (boxes tested: the root's, and both children's at every interior visit), `box_entries` (tests the ray passed, so the child was pushed), `popped_skipped` (entries popped and dropped because a nearer hit had been found since they were pushed), `interior_visits`, `leaf_visits` or `primitive_tests` (triangle tests) |
| `COUNTER_max` | the most any one ray of the kind took (each counter's may be a different ray's) |
| `peak_stack` | the most entries any one search's stack held at once (Bunny's limit is 64) |

### `run_statistics`

How the work was spread over the workers, last. Workers report counts only: there is no
per-worker busy time, since the library reads no clock (ADR 0008); `timings.render_us` is the
whole render's.

| Member | Value |
| --- | --- |
| `band_rows`, `bands` | the rows in a band and the bands the image is cut into (the height over the band height, rounded up): they follow from the size and `--band-rows` |
| `workers` | one record per worker that rendered, worker 0 (the calling thread) first; there are `result.threads` of them. Which worker took which band depends on timing, so each record is information only; the records add up to totals that do not differ |
| `workers[].bands`, `workers[].rows`, `workers[].pixels`, `workers[].rays` | what the worker took and traced |
