# ADR 0018: The scene file `lumen-scene/1`: JSON, decimal numbers, confined paths

Status: accepted (flyingrobots/lumen#186). Decided by the maintainer on 2026-11-15 and confirmed
without change on 2026-12-10. Nothing in this record is built yet: the format is built by
flyingrobots/lumen#212, mesh and texture files by #213, materials by #214 and shapes by #215. The
parts of this record that the maintainer's decision did not fix are listed under
[What this record adds to the decision](#what-this-record-adds-to-the-decision).

## Context

Every scene Lumen renders today is built in code: `SceneSpec` is filled by the built-in scenes'
builders, and a job file names a built-in scene (ADR 0015). The plan (flyingrobots/lumen#217) lets a
person or an agent describe a scene in a file: triangles, analytic shapes, materials, lights, a
camera, and meshes and textures from files beside it.

Three questions decide the format. How are numbers written, when every value in a scene is a Q32.32
fixed-point value and no float may decide one (ADR 0006)? How does a scene name its mesh and texture
files, when a scene file may come from someone else? And who reads those files, when the library has
no file access (ADR 0002)? A fourth is how the format relates to Geordi's ray-traced scene artifact,
which flyingrobots/lumen#6 is to read.

## Decision

### JSON, under the name `lumen-scene/1`

A scene file is a JSON document in the format `lumen-scene/1`. Like the job file of ADR 0015, it is
input: it refuses unknown keys, an error names the JSON path of what is wrong and the rule it
breaks, and its JSON Schema is published as `schemas/lumen-scene-1.schema.json` and embedded in the
binary (flyingrobots/lumen#212). A change that removes, renames or retypes a field is a new version,
`lumen-scene/2`, under ADR 0015's version rule. The fields themselves are not this record's subject:
flyingrobots/lumen#212 writes them down in the reference page `docs/reference/scene-file.md`.

### Numbers: decimal text, converted by `bunny-decimal-q32-32/1`

**Every fixed-point value in a scene file is a JSON number token, and Lumen converts the token's
text, exactly as written, with Bunny's `bunny-decimal-q32-32/1`. No number is ever read into, or
written from, a float.** The rule is Bunny's (`bunny_codec::parse_decimal_q32_32`, already a
dependency, documented in Bunny's `docs/topics/ascii-ply/README.md`, "The Conversion Rule"): for text
`t` with exact rational value `v(t)`,

```text
raw(t) = round_half_even(v(t) * 2^32)
```

and the value is the Q32.32 number with that raw `i64`, or a refusal. JSON's grammar for a number
(`-? int frac? exp?`) is a subset of Bunny's grammar, so every number token JSON accepts reaches the
rule; JSON itself refuses `+1`, `.5`, `5.` and `01`. The rule refuses a value whose rounded raw
value does not fit an `i64` (a value outside about -2^31 to 2^31 units) as `Overflow`, and a value
between `1e-10` and `1e10` in magnitude written with more than 28 significant digits as `TooLong`.
A value smaller in magnitude than half a raw unit, `2^-33`, converts to zero, and so does `-0`. A
refusal is an error at the number's JSON path, like any other broken rule.

Three worked examples, each derived by hand from the rule and checked against exact rational
arithmetic. Write the text as `D * 10^e`, with `D` its digits without leading or trailing zeros:

1. **`0.1` rounds to the nearest raw unit.** `D = 1`, `e = -1`. `2^32 / 10 = 4294967296 / 10`, which
   is 429496729 remainder 6. The remainder is more than half of 10, so the raw value rounds up to
   **429496730**, which is `0.1000000000931322574615478515625`: 0.1 is not a Q32.32 value, and this
   is the nearest one, 0.4 of a raw unit (a raw unit is `2^-32`, about `2.3e-10`) above it.
2. **`-2.5e-1` is exact.** `D = 25`, `e = -2` (one fraction digit, then the exponent -1). The
   magnitude is `25 * 2^32 / 100 = 107374182400 / 100 = 1073741824` with remainder 0, so nothing
   rounds, and the sign gives raw **-1073741824**, exactly -0.25. Geordi's artifact writes the same
   value as the integer `-1073741824`.
3. **`3.49245965480804443359375e-10` is a tie, and goes to even.** This text is exactly `3 / 2^33`:
   `D = 349245965480804443359375` (24 digits), `e = -33`, and `D * 2^32 / 10^33 = 3 / 2 = 1.5`
   exactly. 1.5 lies halfway between raw 1 and raw 2, so the tie goes to the even one, raw **2**. By
   the same rule `1.16415321826934814453125e-10`, exactly `2^-33`, is a tie at 0.5 and converts to
   raw 0.

Why never a float: `1.164153218269348144531250001e-10`, 28 significant digits, is `2^-33 + 10^-37`,
just above the tie at half a raw unit, so the rule gives raw 1. The binary64 value nearest to it is
`2^-33` itself (the difference, `10^-37`, is far below half the binary64 spacing there, `2^-86`);
times `2^32` that is exactly 0.5, and a reader that goes through a float then answers by its own tie
rule (0, if it rounds ties to even), not by the text. With the rule, equal text gives equal bits on
every platform, and the text is the whole definition.

Whole-number fields (counts, sizes, sample counts, the seed, indices) are not fixed-point values:
each is a JSON integer token read as an exact integer within its own range, and a fraction or an
exponent there is refused.

### Mesh and texture files: confined to the scene file's directory, or built in

A scene names each mesh or texture in one of two ways, never ambiguously: a relative path, or the
name of a built-in asset compiled into the binary (such as the Stanford bunny Lumen already embeds).
The two are different members of the file, so a name is never taken for a path.

**The path-confinement rule.** A path is resolved against the directory that holds the scene file,
and the file it names must lie in that directory or below it. The command refuses, before it reads
anything:

- an absolute path: one that starts with `/`, or with a drive letter or `\\` on Windows;
- a path with a `..` component, anywhere in it;
- a path whose location, with every symbolic link in it followed, is not inside the scene file's
  directory, with that directory's own links followed the same way. A link that stays inside is
  followed; a link that leads out is refused (flyingrobots/lumen#213).

`/` is the only separator, so a path means the same file on every platform; a `\` in a path is
refused. A path is a file path, never a URL: Lumen fetches nothing from a network
(flyingrobots/lumen#213). The same rule, against the job file's directory, applies to a job that
names a scene file (flyingrobots/lumen#212).

The rule exists because a scene file may come from someone else, an agent or a download: rendering
it can then read only the files that came with it, never a file elsewhere on the machine into a
texture or an error message.

### The command reads the files; the library receives bytes

The library has no file access (ADR 0002), and this format does not change that. The command reads
the scene file, checks and resolves every path it names, reads those files, and passes the library
the scene's bytes and the bytes of each named file. The library parses the JSON, converts the
numbers, decodes the meshes (Bunny's PLY reader) and textures (`lumen-image`, ADR 0012), applies the
limits and builds the `SceneSpec`. Any front end, such as a WebAssembly build that has bytes but no
file system, can therefore render a scene file without Lumen's command.

The scene's content identity is computed from the `SceneSpec` as for any scene (ADR 0005, at the
encoding version ADR 0011 introduces): the decoded content of each mesh and texture enters it; the
file's formatting, its paths and its asset names do not. The same scene in another directory, or
written with other whitespace or other spellings of the same numbers, has the same identity.

### Limits

A scene file is untrusted input, so every size is checked against a limit before anything is
allocated for it, and a refusal names the limit and the value (the rule ADR 0012 set for decoders):

| What | Limit |
| --- | --- |
| Triangles | a maximum per scene, set by flyingrobots/lumen#212; a primitive is named by a `u32` (`PrimitiveIndex`), so no scene can exceed `2^32` |
| Texels | a maximum per texture and in all, set by flyingrobots/lumen#213 with the file-size limits |
| Pixels | where a file states an image size, the command's limits today: width and height each `1..=32768`, at most `2^27` pixels |
| Samples | where a file states a sample count, the command's limits today: a power of two from 1 to 1024 |

### `lumen-scene/1` and Geordi's `geordi-ray-traced-scene/1`

They are two formats for two readers, and flyingrobots/lumen#6 stays a separate task.

| | `lumen-scene/1` | `geordi-ray-traced-scene/1` |
| --- | --- | --- |
| Owned by | Lumen | Geordi |
| Written by | people and agents, by hand | programs, as an artifact exchanged through Geordi |
| Numbers | decimal text, through `bunny-decimal-q32-32/1` | raw Q32.32 integers under `geordi-fixed-q32.32/1` (0.5 is `2147483648`) |
| Holds | what Lumen's scene model holds: shapes, materials, textures, lights, a lens | what Geordi's profile holds: triangle meshes, diffuse materials, one directional light, a uniform sky, a pinhole camera |
| Read by Lumen in | flyingrobots/lumen#212 to #215 | flyingrobots/lumen#6 |

Both are read into the same `SceneSpec`, so a scene that both can describe has one content identity,
whichever file it came from. `lumen-scene/1` is not a Geordi profile and does not wait for
Geordi's; reading Geordi's artifact stays flyingrobots/lumen#6's task.

### What this record adds to the decision

The maintainer's decision fixed JSON, decimal number tokens through `bunny-decimal-q32-32/1` and
never a float, paths confined to the scene file's directory or built-in asset names, the command
reading the files and the library receiving bytes, the four limits, and a format separate from
Geordi's. The following are this record's, proposed in its pull request for the maintainer's review,
and the tasks that build the format may correct them before the schema merges:

- whole-number fields as exact JSON integers, with a fraction or exponent refused;
- a path and a built-in asset name as two different members;
- `/` as the only separator and `\` refused, and a path never being a URL;
- the symbolic-link test written as "the fully resolved location is inside the fully resolved
  directory".

The values of the triangle and texel limits are left to the tasks that build them.

## Consequences

- Lumen needs a JSON reader that hands over a number token's text: R-DEP-1 allows no registry crate
  (ADR 0012), and many JSON readers turn numbers into floats. flyingrobots/lumen#211 builds one,
  float-free, keeping number tokens verbatim, for the job file of ADR 0015 and for scene files.
- The JSON Schema can describe a number's place and type but cannot see how it is written, nor run
  Bunny's rule; Lumen's validator stays the authority on numbers, as Geordi's validator is for its
  profile.
- An author writes `0.1` and gets the nearest Q32.32 value, stated by a rule anyone can check by
  hand, and the same bits on every platform.
- A scene file and its directory can be moved or shared together. A scene cannot use a file outside
  its directory; sharing a mesh between scenes in different directories means copying it, or a
  built-in asset.

## Alternatives rejected

| Alternative | Why not |
| --- | --- |
| Numbers as JSON floats (binary64) | A float cannot hold most decimal values, so the text would be rounded twice, and the result could differ from the text's nearest Q32.32 value (the example above); ADR 0006 keeps floats out of the core. |
| Raw Q32.32 integers, as Geordi writes them | Exact, but 0.1 is written `429496730`, which nobody writing a scene by hand reads or writes. |
| Numbers as JSON strings (`"0.1"`) | The same text with quotes around every number, and the schema could no longer type a value as a number; the token is already text to a reader that keeps it. |
| Another format (TOML, YAML, a syntax of Lumen's own) | The job file is JSON with a JSON Schema (ADR 0015); one format means one reader and one schema tool. |
| Any path, or absolute paths | Rendering a scene from elsewhere could read any file the user can read. |
| The library reads the files | It would end ADR 0002's rule that the library has no file access, and a front end without a file system could not use the format. |
| Extending Geordi's profile instead of a format of Lumen's | Geordi's profile is another repository's contract, writes raw integers by design and holds only what Geordi's runtimes share; flyingrobots/lumen#6 stays separate. |
