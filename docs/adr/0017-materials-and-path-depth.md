# ADR 0017: Materials and path depth: five materials, `lumen-path/1` and its sampling rule

Status: accepted (flyingrobots/lumen#185). Decided by the maintainer on 2026-11-15 and confirmed on
2026-12-10 with refinements that follow ADR 0016. Nothing in this record is built yet: every scene
still renders under `lumen-diffuse-path/1` or `lumen-smooth-diffuse-path/1`. The parts of this
record that the maintainer's decision did not fix are listed under
[What this record adds to the decision](#what-this-record-adds-to-the-decision).

## Context

Every Lumen material today is diffuse, and every path takes at most one bounce
(`MAX_BOUNCES = 1` in `crates/lumen/src/render.rs`). The plan's power shot
(flyingrobots/lumen#181) and the PBR bunny (flyingrobots/lumen#208) need a mirror, a rough metal,
glass and a material driven by texture maps, and a mirror or glass is only visible through a path
that continues after it: a mirror facing a diffuse card shows the card one bounce later, and two
facing mirrors need as many bounces as reflections are wanted.

Bunny has the scattering samples, each a versioned contract: `bunny-specular-reflection/1`
(flyingrobots/bunny#370, the mirror), `bunny-ggx-conductor/1` (flyingrobots/bunny#371, the rough
metal) and `bunny-dielectric/1` (flyingrobots/bunny#372, glass). Lumen's pin
(`2cd551e248d55407a8f27e84dcb26d1b1d8768bd`) predates all three; each Lumen task moves it.

Three things had to be decided: which materials there are, how deep a path goes and how it ends,
and what happens to the two integrators that exist. ADR 0016 then moved new integrators to Bunny,
which raised a fourth: what of the integrator this record names is Lumen's, and how the sampling
rule stays one rule when Bunny implements it.

## Decision

### Five materials

A material is one of five kinds. Lumen's scene chooses the kind and its parameters; Bunny defines
what the kind's scattering means and computes its samples (ADR 0016's table, "Materials").

| Material | Its parameters | Bunny contract | Lumen task |
| --- | --- | --- | --- |
| Diffuse | an albedo per channel | `bunny-diffuse-shading/1`, and `bunny-smooth-shading/1` at smooth triangles | exists |
| Mirror | a base reflectance per channel | `bunny-specular-reflection/1` | flyingrobots/lumen#203 |
| Rough conductor (GGX) | a base reflectance per channel and a roughness | `bunny-ggx-conductor/1` | flyingrobots/lumen#204 |
| Smooth dielectric | the refractive indices on the two sides | `bunny-dielectric/1` | flyingrobots/lumen#205 |
| Metal-roughness, driven by maps | base-colour, metallic and roughness maps, by the glTF convention | diffuse and GGX lobes, one chosen per hit by the metallic texel; the mixing rule is Bunny's and has no contract yet | flyingrobots/lumen#206 |

Each Lumen task adds the material kind, its content-identity record (ADR 0011's tagged records) and
the provenance's `shading` value under ADR 0007's rule (the contracts the scene's paths actually
use). Texture lookup and normal maps are other records' and tasks' (flyingrobots/lumen#200 to #202,
#229).

### The integrator `lumen-path/1`

A scene with at least one material that is not diffuse renders under a new integrator whose
identity is `lumen-path/1`. It follows each path to a fixed maximum depth and ends it there, with no
Russian roulette.

- **Bunny implements it; the name stays `lumen-path/1`.** ADR 0016 makes new integrators Bunny's
  code and says that an identity is a promise about results, not about which repository holds the
  code. The name keeps the `lumen-` prefix it was decided with on 2026-11-15, as
  `lumen-diffuse-path/1` will when it moves.
- **Depth.** Hit 1 is the surface the camera ray meets, and bounce `d` is the continuation ray that
  leaves hit `d`. With a bounce limit of `N`, a path traces at most bounces 1 to `N`. Hit `N + 1`
  contributes its direct light and nothing after it: no continuation ray is traced from it. A path
  also ends earlier where a ray meets no surface (the sky's radiance), where a material ends it (a
  GGX sample that does not leave the surface is `Absorbed`), or where smooth shading rejects a
  bounce, as it does today. With `N = 1` this is the shape of `lumen-diffuse-path/1`, which has
  `MAX_BOUNCES = 1`.
- **The limit.** `--bounces N`, default 4, at most 16. A render's provenance already has a `bounces`
  field (ADR 0002); under `lumen-path/1` it holds `N`.
- **No Russian roulette.** A path does not end at random, so no decision consumes a sampler value to
  end a path, and a sample's work is bounded: at most `1 + N` closest-hit queries, and the shadow
  rays of at most `N + 1` hits.

### Which sampler values each decision consumes

Every value a path draws comes from Bunny's `bunny-sobol-owen/1` sampler,
`PixelSampler::point(sample, pair)`, which gives a point `[u, v]` in `[0, 1)^2` for each dimension
pair of each sample of a pixel. The sampler holds no state: "consumes pair `p`" means the decision
reads `point(sample, p)`, and two decisions that read different pairs get decorrelated values
(Bunny's optics chapter, "Dimension Pairs"). The pairs are fixed by depth alone:

| Decision | Where | Sampler value | Fixed by |
| --- | --- | --- | --- |
| Sub-pixel offset of the camera ray | the camera | pair 0, `u` and `v` (`PixelSampler::camera_sample`) | `lumen-diffuse-path/1` |
| Direction of bounce 1: the cosine-weighted direction (diffuse), the visible normal (GGX), or the direction of the lobe chosen (metal-roughness) | hit 1 | pair 1, `u` and `v` | `lumen-diffuse-path/1` (`BOUNCE_PAIR = 1`) |
| Choice at hit 1: reflect or refract (dielectric), or diffuse or GGX lobe (metal-roughness) | hit 1 | pair 2, `u` | this record |
| Direction of bounce `d`, for `d` from 2 to `N` | hit `d` | pair `2d - 1`, `u` and `v` | this record |
| Choice at hit `d`, for `d` from 2 to `N` | hit `d` | pair `2d`, `u` | this record |
| Nothing: the mirror's reflection, direct light from the sun and from point lights, the end of a path | any hit | none | `bunny-specular-reflection/1`, `bunny-diffuse-shading/1`, `bunny-point-light/1`; no Russian roulette |

So with the default of 4 bounces a path reads at most pairs 0 to 8: pair 0 at the camera, pairs 1
and 2 at hit 1, 3 and 4 at hit 2, 5 and 6 at hit 3, 7 and 8 at hit 4, and none at hit 5, which takes
direct light only. At the limit of 16 it reads at most pairs 0 to 32. The `v` coordinate of every
even pair is unused.

Three properties follow, and an implementation keeps all three:

- **A pair belongs to a depth, not to a material.** A decision at hit `d` reads pair `2d - 1` or
  `2d` whatever the materials at the hits before it were, and a material that needs no value at a
  hit (the mirror, or diffuse with no choice) leaves its pairs unread without moving later
  decisions to other pairs. Changing one surface's material therefore changes no sampler value read
  at any other depth.
- **`lumen-path/1` at one bounce reads what `lumen-diffuse-path/1` reads.** On a scene whose every
  material is diffuse it reads pair 0 and pair 1 and nothing else, in the same places, so with a
  bounce limit of 1 it renders the same bytes as `lumen-diffuse-path/1` (an acceptance check of
  flyingrobots/lumen#203).
- **A lens needs a pair outside these.** A thin lens (flyingrobots/lumen#194) takes one more pair;
  under `lumen-path/1` it is a pair above 32, which no bounce uses at any limit allowed. Which one
  is that task's to fix.

### This rule is a requirement on Bunny's integrator, then Bunny's own

ADR 0016 puts the sample dimension each decision uses inside the integrator's contract, so the rule
above is Lumen's requirement on Bunny's implementation of `lumen-path/1`, not code Lumen writes.
Bunny's integrator meets it exactly, and its contract states it.

Once Bunny's integrator contract lands and Lumen's pin moves to it, **Bunny's contract is the single
source of truth for the sampling rule**. This record then gets a dated clarification that links to
Bunny's section and says that the table above is history; Lumen's documentation links to Bunny's
section too and does not restate it, so the two repositories cannot drift. A later change to the
rule is a change to Bunny's contract, which changes results, so it is a new identity
(`lumen-path/2`), not an edit of this record.

### Who owns what

| Concern | Lumen | Bunny |
| --- | --- | --- |
| Materials | which kind and parameters each surface has, its content record | what each kind's scattering means, its samples and weights, the metal-roughness mixing rule |
| The integrator | selecting `lumen-path/1` for a scene, and `--bounces` | the path loop: continuation, termination at the limit, the sampling rule above |
| Evidence | provenance (`integrator`, `shading`, `bounces`), ray statistics by depth, golden values | the ray outcomes a caller needs to count, and the typed refusals |

### The existing integrators and their images are unchanged

`lumen-diffuse-path/1` and `lumen-smooth-diffuse-path/1` keep their definitions, and every scene
they render today renders the same bytes. A scene whose every material is diffuse keeps the
integrator `Integrator::for_scene` gives it today (flyingrobots/lumen#203: the new integrator is
chosen by whether a scene has a material that is not diffuse). The built-in scenes are diffuse only,
so their golden image hashes and their provenance do not change. When the diffuse integrators move
to Bunny, they move under ADR 0016's rules for a move, which compare the image, the radiance, the
ray outcomes and the errors.

### What this record adds to the decision

The maintainer's decision fixed the five materials, the name `lumen-path/1`, the fixed depth with
no Russian roulette, `--bounces` with its default of 4 and maximum of 16, the existing integrators'
images, that the sampling rule is stated here as a requirement on Bunny, and that Bunny's contract
then becomes its only statement. The following are this record's, proposed in its pull request for
the maintainer's review, and a reviewer may correct them before Bunny's integrator is built:

- **The pair layout from pair 2 on**: two pairs per depth, interleaved (`2d - 1` for a direction,
  `2d` for a choice), and a choice read from `u`. Pairs 0 and 1 are not this record's choice: they
  are `lumen-diffuse-path/1`'s, and keeping them is what makes the one-bounce comparison hold.
- **That light sampling and the mirror read no value**: true of every light and material named
  here; a light that needs sampler values, such as an area light, changes the rule and so the
  identity.
- **That a lens takes a pair above 32** under `lumen-path/1`.

Open, and not settled by this record: what `--bounces` does on a scene the diffuse integrators
render (flyingrobots/lumen#203 settles it), and a mirror on a smooth-shaded triangle or an analytic
shape, whose reflection Bunny's `bunny-specular-reflection/1` does not yet define (noted on
flyingrobots/lumen#203).

## Consequences

- A mirror, metal or glass scene can be rendered only once Bunny's integrator exists:
  flyingrobots/lumen#203 needs it as well as this record (ADR 0016).
- The image of a scene with many interreflections, such as two facing mirrors, is darker than its
  converged value: the light of paths longer than `N + 1` hits is left out, not estimated. Raising
  `--bounces` reduces the loss; at 16 bounces a path is still bounded.
- A sample's ray count is predictable from the scene and the limit, so a test can state it:
  flyingrobots/lumen#203 checks that two facing mirrors stop at the limit with the predicted count.
- Ray statistics gain counts by depth (flyingrobots/lumen#203); ADR 0008's rule that statistics
  cannot change the image holds for them as for the existing counts.
- A new material is a Bunny contract, a new kind in Lumen's scene and a new provenance value, and it
  does not change an image that does not use it.

## Alternatives rejected

| Alternative | Why not |
| --- | --- |
| Russian roulette after a few bounces | Each depth would consume a sampler value to decide whether to continue, a sample's ray count would vary, and a test could no longer predict it; a fixed limit bounds the work of every sample. |
| One version of the diffuse integrators for all scenes (`lumen-diffuse-path/2` with materials) | Every built-in scene's provenance would change while its pixels did not, and the golden hashes would have to be re-recorded; ADR 0007 rejected the same for smooth shading. |
| An identity per material (`lumen-mirror-path/1`, `lumen-glass-path/1`, ...) | A scene with a mirror and glass would need a name for each combination; one integrator with the material kinds in the scene's content covers them all, and the `shading` field names the contracts used. |
| An unbounded limit | A path between two mirrors would never end. At 16 a sample makes at most 17 closest-hit queries. |
| A sampler pair assigned in the order decisions happen (the next free pair) | A material change at hit 1 would move every later decision to other pairs and change the noise of the whole image; pairs fixed by depth keep each depth's values whatever happens before it. |
| Choices from Bunny's sample hash (`PixelStream::fraction`) instead of a pair | The hash is not stratified; a pair's `u` is, so across a pixel's samples the share that reflect follows the Fresnel probability closely. |
| A principled BSDF with every glTF parameter | More than the scenes planned need; the metal-roughness material covers the PBR bunny's maps, and its coat on the non-metal end is a later task (flyingrobots/lumen#235). |
