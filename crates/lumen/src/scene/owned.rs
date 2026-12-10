//! A scene description that owns its buffers: [`OwnedSceneSpec`], the owned form of
//! [`SceneSpec`], and [`Scene::from_owned`].

use bunny_linalg::{FixedUnitVec3, FixedVec3};
use bunny_optics::Albedo;

use super::{CameraPlacement, Lighting, Scene, SceneError, SceneSpec};

/// What a scene is built from, owning its buffers: [`SceneSpec`] field for field, with each
/// borrowed slice a `Vec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedSceneSpec {
    /// The triangles' vertices, in primitive order.
    pub triangles: Vec<[FixedVec3; 3]>,
    /// The index into `materials` of each triangle, in primitive order.
    pub material_of: Vec<u32>,
    /// The diffuse materials.
    pub materials: Vec<Albedo>,
    /// The vertex normals of each triangle: either empty or one entry per triangle.
    pub normals: Vec<[Option<FixedUnitVec3>; 3]>,
    /// The light and the sky.
    pub lighting: Lighting,
    /// The camera placement.
    pub camera: CameraPlacement,
}

impl OwnedSceneSpec {
    /// Borrows the parts as a [`SceneSpec`].
    #[must_use]
    pub fn as_spec(&self) -> SceneSpec<'_> {
        // Stub for the red commit: borrows nothing.
        SceneSpec {
            triangles: &[],
            material_of: &[],
            materials: &[],
            normals: &[],
            lighting: self.lighting,
            camera: self.camera,
        }
    }
}

impl Scene {
    /// Builds a scene from owned parts.
    ///
    /// # Errors
    ///
    /// Those of [`Scene::new`].
    pub fn from_owned(owned: &OwnedSceneSpec) -> Result<Self, SceneError> {
        // Stub for the red commit: refuses every spec.
        let _ = owned;
        Err(SceneError::Empty)
    }
}
