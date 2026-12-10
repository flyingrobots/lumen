//! Size class: small (in process, no file, no network).
//!
//! `OwnedSceneSpec` through the crate root: a scene built from owned parts is the scene built
//! from their borrow, held to the built-in scenes' golden values (flyingrobots/lumen#74).

use lumen::reference::{
    reference_camera, reference_lighting, reference_material_of, reference_materials,
    reference_triangles,
};
use lumen::scenes::fixed_point::{
    fixed_point_camera, fixed_point_content, fixed_point_lighting, fixed_point_materials,
};
use lumen::{render, ImageSize, OwnedSceneSpec, RenderSettings, Scene};

mod golden;
use golden::{GOLDEN_FIXED_POINT_96X54_4SPP, GOLDEN_REFERENCE_CONTENT};

/// The reference scene's parts, `lumen-reference-scene/4`, as `reference_scene` builds them.
fn reference_parts() -> OwnedSceneSpec {
    OwnedSceneSpec {
        triangles: reference_triangles().expect("the reference triangles place"),
        material_of: reference_material_of(),
        materials: reference_materials().expect("the reference materials are in range").to_vec(),
        normals: Vec::new(),
        lighting: reference_lighting().expect("the reference lighting is in range"),
        camera: reference_camera(),
    }
}

/// The Fixed Point scene's parts, `lumen-fixed-point-scene/2`, as `fixed_point_scene` builds
/// them: its content's triangles, material indices and vertex normals, with its look.
fn fixed_point_parts() -> OwnedSceneSpec {
    let content = fixed_point_content().expect("the Fixed Point content builds");
    OwnedSceneSpec {
        triangles: content.triangles,
        material_of: content.material_of,
        materials: fixed_point_materials().expect("the Fixed Point materials are in range"),
        normals: content.normals,
        lighting: fixed_point_lighting().expect("the Fixed Point lighting is in range"),
        camera: fixed_point_camera(),
    }
}

/// Oracle: `GOLDEN_REFERENCE_CONTENT`, the reference scene's golden content digest. Building
/// from the owned parts and from their borrow must both give it, so the two are equal and
/// neither has lost or reordered a part.
#[test]
fn a_scene_from_owned_parts_has_the_content_digest_of_their_borrow_and_the_golden_one() {
    let owned = reference_parts();
    let digest = |built: Result<Scene, _>| built.map(|scene| scene.content_id().to_string());
    let from_owned = digest(Scene::from_owned(&owned));
    let from_borrow = digest(Scene::new(&owned.as_spec()));
    let golden = Ok(GOLDEN_REFERENCE_CONTENT.to_owned());
    assert_eq!(
        (from_owned, from_borrow),
        (golden.clone(), golden),
        "digest check: (Scene::from_owned, Scene::new(as_spec)) of the reference scene's parts \
         against GOLDEN_REFERENCE_CONTENT"
    );
}

/// Oracle: `GOLDEN_FIXED_POINT_96X54_4SPP`, the Fixed Point scene's golden image hash at 96 by
/// 54 pixels, 4 samples per pixel, seed 0. The scene has vertex normals, so the hash also
/// holds the normals `as_spec` lends.
#[test]
fn the_fixed_point_scene_from_owned_parts_renders_to_its_golden_image_hash() {
    let owned = fixed_point_parts();
    let size = ImageSize::new(96, 54).expect("valid size");
    let settings = RenderSettings::new(4, 0).expect("valid settings");
    let hash = Scene::from_owned(&owned)
        .map(|scene| render(&scene, size, settings).expect("renders").image.hash());
    assert_eq!(
        hash,
        Ok(GOLDEN_FIXED_POINT_96X54_4SPP.to_owned()),
        "image hash check: Scene::from_owned of the Fixed Point scene's parts against \
         GOLDEN_FIXED_POINT_96X54_4SPP"
    );
}
