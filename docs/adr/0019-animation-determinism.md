# ADR 0019: The animation determinism contract

Status: proposed (flyingrobots/lumen#58), to be accepted by the maintainer in its pull request.
Three of its parts are already decided, by the maintainer on 2026-12-10, and are recorded here as
decided: where Motion lives (flyingrobots/lumen#60), the time model (flyingrobots/lumen#61) and
the GIF palette (flyingrobots/lumen#67). The plan's issues call this record "ADR 0006"; that
number belongs to the nondeterminism gate. Nothing in this record is built yet.

Motion, Lumen's planned animation layer (flyingrobots/lumen#59), lives in a new library crate,
`lumen-motion`, at `crates/lumen-motion`, with a command of its own, also `lumen-motion`
([decided 2026-12-10](https://github.com/flyingrobots/lumen/issues/60#issuecomment-7579802327)).
The crate depends on `lumen` and Bunny; `lumen` does not depend on it, and `lumen render` is
unchanged. The command is not called `motion`, which clashes with the Linux `motion` video daemon
on a shared `PATH`. The crate inherits the workspace lints, `cargo deny` checks it against
`deny.toml`, and the file-length gate reads it. Its GIF encoder is a module, `gif`, of
`lumen-motion`, split into a crate of its own only if a second user appears; the PNG writer stays
in `lumen`. The pull request that adds the crate makes it a second deterministic root of
`xtask nondeterminism` (`xtask/src/workspace.rs`), since `lumen` does not reach it, and adds its
library (`--lib`) to the WebAssembly job, compiled for `wasm32-unknown-unknown` and tested on
`wasm32-wasip1`, as `lumen`'s is.

## Context

`RenderProvenance` promises that equal provenance means equal RGBA8 bytes (ADR 0002), and a
scene's content identity binds that promise to the scene's input (ADR 0005). An animation is a
sequence of scenes rendered under one size and one set of settings, so the promise has to be
extended to it before any of its code exists; otherwise the first implementation decides what
frame N depends on by accident, and the decision is found later in a cache or a `static`. A
decision about content identity needs an ADR (CONTRIBUTING, "Record a decision").

This record states, once and testably, what makes frame N of an animation what it is: what it is
computed from, how time is counted, which identities name an animation and its pictures, and what
a GIF of it may depend on.

## Decision

### Purity: frame N is a function of the animation and N

An animation is a pure function from its description (the scene description and the timeline)
and a frame index to a scene. In code it is the `Animation` trait of flyingrobots/lumen#66, whose
`scene_at(&self, frame: Frame)` takes `&self` and returns the frame's scene description or a
typed error. No call leaves state that a later call can see. A cache is allowed only when it is
keyed on every input and its presence cannot be observed in any result. Rendering a frame
(`render_frame`) reads no other frame.

### Time: a tick is a frame

Time is an integer count of frames at a rational rate: no floating point, no wall clock and no
accumulated delta, so frame N's time never depends on frame N - 1. The model was
[decided on 2026-12-10](https://github.com/flyingrobots/lumen/issues/61#issuecomment-7579802719):

- **A tick is a frame.** Frame N is tick N. A `Timeline` holds a `FrameRate { num, den }`, reduced,
  both `u32`.
- **A duration** is `Ticks(u32)`, or seconds as an exact rational `Seconds::new(n, d)`, converted
  once, when the timeline is built:
  `ticks = round_half_even(n * rate.num / (d * rate.den))`. Nothing is re-timed after that.
- **A tween whose duration rounds to 0 ticks is refused** with a typed error, a variant of a
  `#[non_exhaustive]` error enum, like Lumen's other refusals. An instant change is a separate,
  explicit `set` call.

| Duration | Rate | Exact ticks | Ticks |
| --- | --- | --- | --- |
| 1.5 s, `Seconds::new(3, 2)` | 25 fps, `25/1` | 37.5 | 38, the even neighbour |
| 0.5 s, `Seconds::new(1, 2)` | 25 fps, `25/1` | 12.5 | 12, the even neighbour |
| 1 s, `Seconds::new(1, 1)` | 30000/1001 fps | 29.97... | 30 |
| 0 s | any | 0 | 0, and a tween of it is refused |

_Table 1. Worked examples of the rounding rule. A half rounds to the even
neighbour, and a zero-tick tween is an error, not an instant change._

A fine tick independent of frames was rejected; it can return later as a new timeline version,
`motion-timeline/2`, without changing any frame this model produces. Floating-point seconds are
forbidden. The exact rate stays in the timeline: only the GIF writer rounds, by its own delay rule
(below).

### Frame independence

Frame N renders to the same RGBA8 bytes alone (`--frame N`), within a sequence, in any order of
frames and at any thread count or band height. This follows from purity and from ADR 0003, under
which the schedule changes no pixel; it is stated separately because it is what a test can check
directly, over many orders (flyingrobots/lumen#73).

### One seed for every frame

Every frame of an animation is rendered with the animation's one seed, from its one
`RenderSettings`. The noise pattern is then the same in every frame, which also compresses better
in a GIF. A seed per frame (the seed folded with the frame index, for instance) is a possible
later option under an identity of its own; it is not the default.

### Identities

An animation has two digests, split as a render's provenance splits scene content from the image
hash: one names the input, one the pictures. `lumen-animation/1` names this whole contract.

| Identity | Names |
| --- | --- |
| `lumen-animation/1` | This contract: purity, time, frame independence, the seed policy, the two digests, errors and GIF bytes |
| `lumen-animation-content/1` | An animation's input: the size, settings, frame count, rate and every frame's scene content |
| `lumen-animation-image/1` | An animation's pictures: every frame's image hash, in order |
| `motion-timeline/1` | Scheduling and sampling of the timeline: placements, the same-property rule and values at a tick |
| `motion-bake/1` | Object transforms baked into world-space triangles |
| `bunny-lerp/1`, `bunny-ease/1` | Interpolation and easing, Bunny's contracts |
| `lumen-gif/1` | GIF bytes: palette, dither, delays and container |

_Table 2. The identities an animation's results depend on. The two digests are values; the
others name rules, each versioned on its own._

The evaluation rules do not enter either digest. They decide each frame's scene, and the frame's
scene content identity covers that scene, so a change to a rule that changes a frame changes the
content digest, and one that changes nothing changes nothing.

#### `lumen-animation-content/1`

The content digest is SHA-256 (FIPS 180-4) of the bytes below, nothing before or after, written
`sha256:` and 64 lowercase hexadecimal digits, as ADR 0005's is. The conventions are ADR 0005's:
every integer is little-endian, every count and length is a `u64`, no `usize` appears.

| Order | Field | Bytes |
| --- | --- | --- |
| 1 | length of the version string, `25` | `u64` |
| 2 | the version string `lumen-animation-content/1` | 25, ASCII |
| 3 | the image width, then the height | two `u32` |
| 4 | the samples per pixel, then the seed | two `u32` |
| 5 | frame count `F` | `u64` |
| 6 | the rate's numerator, then its denominator, reduced | two `u32` |
| 7 | per frame, from frame 0 to frame `F - 1`: its `SceneContentId` (`to_bytes()`) | `32 * F` |

_Table 3. The byte encoding of `lumen-animation-content/1`, 65 + 32F bytes. Every field has a fixed
length or follows the count that gives it, so the stream decodes from the front._

Each frame's identity is the one `Scene::content_id` returns, under the scene content encoding in
force; that is `lumen-scene-content/2` (ADR 0005) when this is written, and ADR 0011 plans a
version 3. Each frame's digest is taken over a stream that starts with the scene encoding's
version, so a new scene encoding changes every animation's content digest. The rate is reduced
first, so `50/2` and `25/1` encode alike. Not included, as in ADR 0005: the thread count and band
height, which change no pixel; the animation's human-readable name; and the contract identities
and Bunny commit, which are provenance fields of their own.

**Worked example.** Two frames of a one-triangle scene at 16 by 9 pixels, 4 samples per pixel,
seed 0, 25 fps. Frame 0 is the scene of
`a_one_triangle_scene_has_the_content_identity_python_computed` (`crates/lumen/tests/library.rs`)
without vertex normals: the triangle (0, 0, 0), (1, 0, 0), (0, 1, 0), material 0, one albedo of
0.5, a sun toward +Z of irradiance 1, a sky of 0.25, the camera at (0, 0, 5) looking along -Z
with up +Y and a tangent of 0.5. Frame 1 is the same scene with the camera at (1, 0, 5). With
`ONE = 1 << 32`:

```python
import hashlib, struct

ONE = 1 << 32
i64 = lambda *v: struct.pack('<%dq' % len(v), *v)
u32 = lambda *v: struct.pack('<%dI' % len(v), *v)
u64 = lambda *v: struct.pack('<%dQ' % len(v), *v)

def scene(camera_x):  # lumen-scene-content/2, ADR 0005's table
    b = u64(21) + b'lumen-scene-content/2' + u64(1)
    b += i64(0, 0, 0, ONE, 0, 0, 0, ONE, 0) + u32(0)
    b += u64(1) + i64(ONE // 2, ONE // 2, ONE // 2)
    b += b'\x01' + i64(0, 0, ONE) + i64(ONE, ONE, ONE)
    b += i64(ONE // 4, ONE // 4, ONE // 4)
    b += i64(camera_x, 0, 5 * ONE, 0, 0, -ONE, 0, ONE, 0, ONE // 2)
    return hashlib.sha256(b + u64(0)).digest()

a = u64(25) + b'lumen-animation-content/1'
a += u32(16, 9) + u32(4, 0) + u64(2) + u32(25, 1)
a += scene(0) + scene(ONE)
print(len(a), hashlib.sha256(a).hexdigest())
```

_Listing 1. The worked example, built from Table 3 and ADR 0005's encoding. It prints `129`, the
stream's length, and the animation's digest below without its `sha256:` prefix._

| Value | Digest |
| --- | --- |
| Frame 0's scene content | `sha256:9241f863968f50ae6c6ad6d828e0d5b57d91781e5b27be76f1bbd906087b0f6b` |
| Frame 1's scene content | `sha256:9dab1e85119b4700bb8206dd766e641fd8146bcbd14ef29682025eee06b4f64a` |
| The animation's content | `sha256:2816e4bb3508b3d1a06905fb9744f5ab90f08c0ae26a759ee77a4dae53330f64` |
| The same, frames swapped | `sha256:433b8483debc5235fd8f34f72311cb3390bc99743ac8b25041c8593f08972acf` |

_Table 4. The worked example's digests, computed with Python's `hashlib`; the animation's 129
bytes were also hashed with `shasum -a 256`, which agrees. Frame 0's is the golden Lumen already
checks, so the scene half of the script agrees with Lumen's encoder; swapping the frames changes
the animation's digest._

#### `lumen-animation-image/1`

The image digest is SHA-256 of a `u64` length `23`, the version string `lumen-animation-image/1`,
then each frame's image hash (ADR 0009) as its 32 raw bytes, from frame 0 to the last. The records
have a fixed length and run to the end, so no count is needed. As with one image's hash, the
digest names pictures only together with their size, which the content digest carries.

### Errors, not clamps

A frame whose triangles leave the trace domain, or whose camera or light Bunny refuses, is a typed
error that names the frame and, where one is to blame, the object. Nothing is clamped silently.

### GIF bytes

For `lumen-gif/1`, the common frame width and height, the ordered RGBA8 frame buffers, the rate
and the loop count determine the GIF bytes. Each frame's palette and pixels depend on that frame alone.
[Decided 2026-12-10](https://github.com/flyingrobots/lumen/issues/67#issuecomment-7579803208) for
`lumen-gif/1`:

- **The palette is fixed**, the same for every frame: a 6×6×6 colour cube (216 entries, levels 0,
  51, 102, 153, 204 and 255 per channel) and a 40-step grey ramp, `51 * i + round(j * 51 / 9)` for
  `i` in `0..=4` and `j` in `1..=8`. No ramp value falls on a half, so the rounding mode does not
  matter.
- **The dither is the 8 by 8 Bayer ordered dither**; error diffusion is rejected.
- **A per-frame median-cut palette** (flyingrobots/lumen#71) may come later as an opt-in under its
  own identity. One palette over all frames is rejected; it could return as `lumen-gif/2`.

Frame delays are whole centiseconds, which do not divide evenly at rates such as 24 or 30000/1001
fps. The timeline keeps the exact rate; the delay rule of `lumen-gif/1` (flyingrobots/lumen#69)
rounds: frame i's delay is
`round_half_up((i + 1) * 100 * den / num) - round_half_up(i * 100 * den / num)`, in integer
arithmetic, so the elapsed time never drifts and each delay depends on i alone. A rate that would
need a delay under 2 centiseconds, which is any rate above 50 fps (60 fps among them), is refused
with a typed error. A frame is never encoded as a difference from the one before it.

### Goldens

The demo animation's two digests (flyingrobots/lumen#68) are golden values. One tiny animation's
digests are also computed outside Lumen, with Python's `hashlib`, from the byte tables above, so
that the encoder and Lumen's SHA-256 are not checked only against themselves.

### What enforces each point

| Point | Enforced by |
| --- | --- |
| Purity | flyingrobots/lumen#66 (`scene_at(&self, …)`, the call-counting mutation), flyingrobots/lumen#82 (a memoising `pose_at` fails a seeded random-order test), flyingrobots/lumen#73 (an impure wrapper turns the order test red) |
| Time | flyingrobots/lumen#66 (`FrameRate` reduced, a zero numerator or denominator refused), flyingrobots/lumen#81 (integer start ticks from hand-derived tables, both half-even ties in Table 1: 37.5 → 38 and 12.5 → 12, a zero-tick tween refused) |
| Frame independence | flyingrobots/lumen#73 (random orders, 1 and 4 threads, band heights 1 and 8, native and `wasm32-wasip1`), flyingrobots/lumen#64 (`--frame 7` equals frame 7 of the run), flyingrobots/lumen#65 (a one-frame GIF equals that frame of the full GIF) |
| One seed | flyingrobots/lumen#66 (`render_frame` takes one `RenderSettings`), flyingrobots/lumen#62 (the content encoding has one seed field), flyingrobots/lumen#73 (render the same scene at indices 0 and 1 with seed-sensitive settings and compare both frames to a direct still render using the declared seed. Verify that replacing the seed with `seed ^ frame_index` fails the comparison at index 1) |
| Identities | flyingrobots/lumen#62 (both digests, the by-hand encoding test, one-field-changed cases, the frame-count mutation) |
| Errors, not clamps | flyingrobots/lumen#66 (`FrameError` names the frame), flyingrobots/lumen#79 (`OutsideTraceDomain` names the object), flyingrobots/lumen#76 (camera refusals with the frame), flyingrobots/lumen#97 (irradiance refusal with the frame) |
| GIF bytes | flyingrobots/lumen#72 (the fixed palette and dither), flyingrobots/lumen#69 (the container and delay rule, 60 fps refused), flyingrobots/lumen#65 (the same bytes on 1 and 8 threads) |
| Goldens | flyingrobots/lumen#62 (the Python-computed digest), flyingrobots/lumen#68 (the demo's content digest), flyingrobots/lumen#64 and #65 (image and GIF goldens) |

_Table 5. Each point of this record and the plan issues that enforce it._

## Consequences

- Any frame, or any range, can be rendered without its predecessors, and frames rendered on
  several machines can be compared by hash.
- A change to the scene content encoding, the size, the settings, the rate, the frame count or any
  frame's scene changes the content digest. A change to an evaluation rule that changes a frame
  changes it too, through that frame.
- An animation whose noise should differ per frame cannot be expressed under
  `lumen-animation-content/1`: it needs a new identity.
- The documentation describes this contract as current behaviour only once the implementation
  issues land. The decision stays proposed until the maintainer accepts it on this pull request.

## Rejected

- **Letting the first implementation define the contract.** The record would then document
  accidents.
- **Stateful sampling** (`advance()`, then `render()`): fast to write, but it breaks `--frame N`
  and random access.
- **The seed folded into the frame index, by default**: the noise pattern would change in every
  frame, and a GIF of it would compress worse (above).
- **A fine tick independent of frames, and floating-point seconds**: rejected by the time decision
  (above).
- **Hashing the GIF bytes as the animation's identity**: it would tie the identity to the encoder
  and its palette, as hashing a PNG would tie the image hash to its encoder (ADR 0009).
- **Hashing every frame's RGBA8 bytes directly** for the image digest: it repeats what each frame's
  image hash already is.
