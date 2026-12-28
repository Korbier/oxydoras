//! Exemple : envoyer de grosses données dans la mémoire du GPU, où elles restent.
//!
//! Elles passent par `RenderFrame::staging`, quelques Mio par frame. L'arène, elle, garde la taille d'une frame ordinaire, quel que soit le
//! chargement.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{assert_no_validation_message, create_context, create_context_with};
use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Material, Texture};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::mesh::Mesh;
use oxydoras_core::rendering::{FrameArena, GpuMaterials, GpuMeshes, GpuTextures, Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkBufferUsageFlags, VkPipelineStageFlags};

const DESCRIPTION: PresenterDescription = PresenterDescription { width: 64, height: 48, vsync: false, frames_in_flight: 2 };

/// La taille des deux buffers de la frame, en octets.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sizes {
    arena: u64,
    staging: u64,
}

/// Reçoit des ressources sans rien dessiner, et note la taille des buffers.
struct LoadingRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    sizes: Rc<RefCell<Vec<Sizes>>>,
}

impl LoadingRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, sizes: Rc<RefCell<Vec<Sizes>>>) -> Result<Self, GameError> {
        Ok(Self {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
            sizes,
        })
    }
}

impl Renderer for LoadingRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        self.textures.update(frame)?;
        self.materials.update(frame, &self.textures)?;
        self.sizes.borrow_mut().push(Sizes { arena: frame.arena.push(&[0u32])?.buffer.size(), staging: frame.staging.push(&[0u32])?.buffer.size() });
        Ok(())
    }
}

#[test]
fn a_loading_does_not_touch_the_arena() -> Result<(), CoreError> {
    const FRAMES: usize = 300;
    const BUDGET: u64 = 1024 * 1024;

    let Some(context) = create_context_with(DeviceDescription { use_bindless_descriptor: true, ..Default::default() })? else {
        return Ok(());
    };
    let (assets, updates) = Assets::new();
    let sizes = Rc::new(RefCell::new(Vec::new()));
    let seen = sizes.clone();
    let mut presenter = Presenter::new(context, &DESCRIPTION, Box::new(move |context| Ok(Box::new(LoadingRenderer::new(context, updates, sizes)?))))?.with_upload_budget(BUDGET);

    let terrain = Mesh::terrain(100.0, 400, |x, z| x.sin() * z.cos());
    let texture = Texture::from_fn(1024, 1024, |x, y| [x as u8, y as u8, 0, 255]);
    let weight = (size_of_val(&terrain.vertices[..]) + size_of_val(&texture.pixels[..])) as u64;
    assets.meshes.add(terrain)?;
    assets.textures.add(texture)?;
    for _ in 0..5_000 {
        assets.materials.add(Material::default());
    }
    for _ in 0..FRAMES {
        presenter.draw(64, 48, &SceneView::default())?;
    }
    drop(presenter);
    assert_no_validation_message();
    assert!(assets.progress().is_complete());

    let seen = seen.borrow();
    // Le chargement pèse bien plus que le budget d'une frame, mais le buffer de passage ne le suit pas : il grandit en doublant.
    assert!(weight > 8 * BUDGET);
    let largest = seen.iter().map(|sizes| sizes.staging).max().unwrap();
    assert!((BUDGET..4 * BUDGET).contains(&largest), "{largest}");
    assert!(seen.iter().all(|sizes| sizes.arena == FrameArena::INITIAL_SIZE), "l'arène ne sert pas au chargement");
    // La mémoire est rendue après un moment de calme.
    assert!(seen[FRAMES - 1].staging < BUDGET / 4, "{:?}", seen[FRAMES - 1]);
    Ok(())
}

/// Le `Renderer` peut aussi remplir ses propres buffers.
#[test]
fn copies_data_that_stays_on_the_gpu() -> Result<(), CoreError> {
    struct CopyRenderer(Rc<Buffer>);

    impl Renderer for CopyRenderer {
        fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
            for (index, content) in [[1u32, 2], [3, 4]].iter().enumerate() {
                let slice = frame.staging.push(content)?;
                let region = VkBufferCopy { src_offset: slice.offset, dst_offset: index as u64 * slice.size, size: slice.size };
                frame.commands.transfer_buffer_to_buffer(slice.buffer, &self.0, &region)?;
            }
            // Rend la copie visible au CPU.
            frame.commands.buffer_barrier(
                &self.0,
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT),
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT),
            );
            Ok(())
        }
    }

    let Some(context) = create_context()? else { return Ok(()) };
    let mut result = Buffer::new(context.device(), &BufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    result.map()?;
    let result = Rc::new(result);
    let destination = result.clone();
    let mut presenter = Presenter::new(context, &DESCRIPTION, Box::new(|_| Ok(Box::new(CopyRenderer(destination)))))?;
    presenter.draw(64, 48, &SceneView::default())?;
    drop(presenter);
    assert_no_validation_message();
    assert_eq!(result.read()?, [1u32, 2, 3, 4].map(u32::to_ne_bytes).concat());
    Ok(())
}
