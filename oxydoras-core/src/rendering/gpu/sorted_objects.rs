use std::ops::Range;
use glam::Mat3;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::{VkCullModeFlags, VkDynamicState, VkFrontFace};
use crate::rendering::asset::Transparency;
use crate::rendering::{GpuMaterials, GpuMeshes, RenderFrame};
use crate::scene::{Camera, ObjectView};

/// Les objets prêts d'une scène, dans l'ordre où il faut les dessiner : ceux qui cachent ce qui est derrière eux, puis ceux qui le laissent voir.
///
/// Un objet transparent se mélange à ce qui est déjà dans l'image : il passe donc après tout le reste, du plus loin au plus près. L'ordre des
/// opaques, lui, ne se voit pas : ils sont rangés pour coûter le moins de commandes possible.
///
/// Il faut deux pipelines, qui ne diffèrent que par deux réglages. Tous deux laissent choisir les faces au dernier moment, avec
/// [`DYNAMIC_STATES`](Self::DYNAMIC_STATES) :
///
/// ```no_run
/// use oxydoras_core::rendering::SortedObjects;
/// use oxydoras_ext_vulkan::toolkit::pipeline::PipelineDescription;
/// use oxydoras_ext_vulkan::toolkit::vk::VkPipelineColorBlendAttachmentState;
///
/// // ... avec les shaders, les sommets et les formats du jeu
/// let opaque = PipelineDescription { dynamic_states: &SortedObjects::DYNAMIC_STATES, ..Default::default() };
/// let blended = PipelineDescription {
///     color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::with_blending()],
///     depth_write_enable: false, // une vitre ne cache pas la suivante
///     ..opaque
/// };
/// ```
///
/// Puis, à chaque frame :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, RenderFrame, SortedObjects};
/// use oxydoras_ext_vulkan::toolkit::pipeline::Pipeline;
///
/// fn draw(frame: &RenderFrame, meshes: &GpuMeshes, materials: &GpuMaterials, opaque: &Pipeline, blended: &Pipeline) -> Result<(), GameError> {
///     let sorted = SortedObjects::new(&frame.view.objects, frame.view.cameras.main(), materials, meshes);
///     for object in sorted.objects() {
///         // ... envoyer sa matrice et son matériau, dans cet ordre
///     }
///     frame.commands.bind_graphic_pipeline(opaque);
///     sorted.draw_opaque(frame, meshes)?;
///     frame.commands.bind_graphic_pipeline(blended);
///     sorted.draw_blended(frame, meshes)?;
///     Ok(())
/// }
/// ```
///
/// La couleur d'un objet découpé (`Transparency::Cutout`) reste opaque : il est avec eux, et c'est au shader de jeter ses pixels vides.
///
/// Le tri se fait par objet, selon le milieu de son mesh : deux vitres qui se traversent se mélangent dans le mauvais ordre.
#[derive(Debug, Clone, Default)]
pub struct SortedObjects {
    objects: Vec<ObjectView>,
    /// Une valeur par objet, à la même place.
    faces: Vec<Faces>,
    /// Le nombre d'objets opaques, qui sont les premiers.
    opaque_count: usize,
}

/// Les faces du mesh que le GPU doit dessiner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Faces {
    is_double_sided: bool,
    /// Un miroir inverse le sens dans lequel tournent les triangles : l'avant serait pris pour l'arrière.
    is_mirrored: bool,
}

impl SortedObjects {
    /// À donner à `PipelineDescription::dynamic_states`. Sans les deux derniers, Vulkan interdit de choisir les faces au moment de dessiner.
    pub const DYNAMIC_STATES: [VkDynamicState; 4] = [VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR, VkDynamicState::VK_DYNAMIC_STATE_CULL_MODE, VkDynamicState::VK_DYNAMIC_STATE_FRONT_FACE];

    /// Trie pour une caméra : avec plusieurs, un tri pour chacune. À appeler après `GpuMeshes::update` et `GpuMaterials::update`.
    pub fn new(objects: &[ObjectView], camera: &Camera, materials: &GpuMaterials, meshes: &GpuMeshes) -> Self {
        let mut opaque = Vec::with_capacity(objects.len());
        let mut blended = Vec::new();
        // Ce qui n'est pas encore arrivé en entier n'est pas dessiné.
        for object in objects.iter().filter(|object| meshes.range(object.mesh).is_some() && materials.is_ready(object.material)) {
            let material = materials.description(object.material);
            let faces = Faces {
                is_double_sided: material.double_sided,
                is_mirrored: Mat3::from_mat4(object.world_from_object).determinant() < 0.0,
            };
            if matches!(material.transparency, Transparency::Blended { .. }) {
                // Le milieu du mesh, et non l'origine de l'objet : dans un modèle, elle est souvent la même pour tous.
                let middle = object.world_from_object.transform_point3(meshes.middle(object.mesh));
                blended.push((middle.distance_squared(camera.position), faces, *object));
            } else {
                opaque.push((faces, *object));
            }
        }
        // Les faces d'abord, car en changer demande une commande. Puis les meshes : le GPU dessine ensemble ceux qui se suivent.
        opaque.sort_unstable_by_key(|(faces, object)| (*faces, object.mesh));
        blended.sort_by(|(a, ..), (b, ..)| b.total_cmp(a));

        let opaque_count = opaque.len();
        let (faces, objects) = opaque.into_iter().chain(blended.into_iter().map(|(_, faces, object)| (faces, object))).unzip();
        Self { objects, faces, opaque_count }
    }

    /// Les objets prêts, dans l'ordre du dessin : dans le shader, `gl_InstanceIndex` est leur place dans cette liste.
    pub fn objects(&self) -> &[ObjectView] {
        &self.objects
    }

    /// Dessine les objets opaques et ceux qui sont découpés, avec le pipeline et les descriptor sets déjà liés.
    pub fn draw_opaque(&self, frame: &RenderFrame, meshes: &GpuMeshes) -> Result<(), VkError> {
        self.draw(frame, meshes, 0..self.opaque_count)
    }

    /// Dessine les objets transparents, avec leur pipeline déjà lié. À appeler en dernier : ce qui serait dessiné ensuite passerait devant eux.
    pub fn draw_blended(&self, frame: &RenderFrame, meshes: &GpuMeshes) -> Result<(), VkError> {
        self.draw(frame, meshes, self.opaque_count..self.objects.len())
    }

    /// Un dessin par suite d'objets aux mêmes faces, sans changer leur ordre.
    fn draw(&self, frame: &RenderFrame, meshes: &GpuMeshes, range: Range<usize>) -> Result<(), VkError> {
        let mut first = range.start;
        for group in self.faces[range].chunk_by(|a, b| a == b) {
            let Faces { is_double_sided, is_mirrored } = group[0];
            frame.commands.set_cull_mode(if is_double_sided { VkCullModeFlags::VK_CULL_MODE_NONE } else { VkCullModeFlags::VK_CULL_MODE_BACK_BIT });
            frame.commands.set_front_face(if is_mirrored { VkFrontFace::VK_FRONT_FACE_CLOCKWISE } else { VkFrontFace::VK_FRONT_FACE_COUNTER_CLOCKWISE });
            let next = first + group.len();
            meshes.draw(frame, first as u32, self.objects[first..next].iter().map(|object| object.mesh))?;
            first = next;
        }
        Ok(())
    }
}
