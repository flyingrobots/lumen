//! A scene description that owns its buffers: [`OwnedSceneSpec`], the owned form of
//! [`SceneSpec`], and [`Scene::from_owned`].
//!
//! A [`SceneSpec`] borrows its slices, so a function that builds a scene's parts (one frame of
//! an animation, say) cannot return it: the buffers it borrows would be dropped. Such a
//! function returns an [`OwnedSceneSpec`] instead, and the caller builds from it. Building
//! changes nothing else: [`Scene::from_owned`] is [`Scene::new`] of the borrow, with the same
//! checks, errors and content identity.

use bunny_linalg::{FixedUnitVec3, FixedVec3};
use bunny_optics::Albedo;

use super::{CameraPlacement, Lighting, Scene, SceneError, SceneSpec};

/// What a scene is built from, owning its buffers: [`SceneSpec`] field for field, with each
/// borrowed slice a `Vec`.
///
/// The fields are public raw input, as in [`SceneSpec`]: nothing is checked until the scene is
/// built ([`Scene::from_owned`]). It holds only owned values, so it can be returned from a
/// function or sent to another thread.
///
/// # Examples
///
/// A function that builds a scene's parts returns them, and the caller builds the scene:
///
/// ```
/// use bunny_linalg::FixedVec3;
/// use bunny_num::FixedQ32_32;
/// use lumen::reference::{reference_camera, reference_lighting, reference_materials};
/// use lumen::{OwnedSceneSpec, Scene};
///
/// fn one_triangle(depth: i64) -> Result<OwnedSceneSpec, Box<dyn std::error::Error>> {
///     let at = |x: i64, y: i64| {
///         let unit = |n: i64| FixedQ32_32::from_raw(n << 32);
///         FixedVec3::new(unit(x), unit(y), unit(-depth))
///     };
///     Ok(OwnedSceneSpec {
///         triangles: vec![[at(-4, -1), at(4, -1), at(0, 3)]],
///         material_of: vec![0],
///         materials: reference_materials()?.to_vec(),
///         normals: Vec::new(),
///         lighting: reference_lighting()?,
///         camera: reference_camera(),
///     })
/// }
///
/// let owned = one_triangle(4)?;
/// let scene = Scene::from_owned(&owned)?;
/// assert_eq!(scene.triangles().len(), 1);
/// assert_eq!(scene.content_id(), Scene::new(&owned.as_spec())?.content_id());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedSceneSpec {
    /// The triangles' vertices, in primitive order, as in [`SceneSpec::triangles`].
    pub triangles: Vec<[FixedVec3; 3]>,
    /// The index into `materials` of each triangle, in primitive order, as in
    /// [`SceneSpec::material_of`].
    pub material_of: Vec<u32>,
    /// The diffuse materials, as in [`SceneSpec::materials`].
    pub materials: Vec<Albedo>,
    /// The vertex normals of each triangle: either empty or one entry per triangle, as in
    /// [`SceneSpec::normals`].
    pub normals: Vec<[Option<FixedUnitVec3>; 3]>,
    /// The light and the sky.
    pub lighting: Lighting,
    /// The camera placement.
    pub camera: CameraPlacement,
}

impl OwnedSceneSpec {
    /// Borrows the parts as a [`SceneSpec`]: each slice is the whole of its `Vec`, in order.
    /// Allocates and checks nothing.
    #[must_use]
    pub fn as_spec(&self) -> SceneSpec<'_> {
        SceneSpec {
            triangles: &self.triangles,
            material_of: &self.material_of,
            materials: &self.materials,
            normals: &self.normals,
            lighting: self.lighting,
            camera: self.camera,
        }
    }
}

impl Scene {
    /// Builds a scene from owned parts: [`Scene::new`] of [`OwnedSceneSpec::as_spec`], so the
    /// scene, and its content identity, are those of the borrow. `owned` is only read; the
    /// scene keeps copies of what it needs, as [`Scene::new`] does.
    ///
    /// # Errors
    ///
    /// Those of [`Scene::new`], for the same reasons.
    pub fn from_owned(owned: &OwnedSceneSpec) -> Result<Self, SceneError> {
        Self::new(&owned.as_spec())
    }
}
