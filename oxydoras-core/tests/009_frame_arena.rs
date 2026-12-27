//! Exemple : envoyer au GPU des données qui changent à chaque frame.
//!
//! Le `Renderer` les écrit dans `RenderFrame::arena`, sans créer de buffer ni attendre le GPU. Ici, le GPU ne dessine rien : il recopie ce
//! qu'il lit dans un buffer que le test relit à la fin.

mod common;

use std::rc::Rc;

use bytemuck::NoUninit;
use common::{assert_no_validation_message, create_context};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::{FrameArena, FrameSlice, Presenter, PresenterDescription, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::Context;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkBufferUsageFlags, VkDescriptorSetLayoutBinding, VkDescriptorType, VkPipelineStageFlags, VkShaderStageFlags};

const FRAMES_IN_FLIGHT: usize = 2;
const DESCRIPTION: PresenterDescription = PresenterDescription { width: 64, height: 48, vsync: false, frames_in_flight: FRAMES_IN_FLIGHT as u32 };

/// Un renderer réduit à une fonction, qui reçoit aussi le numéro de la frame depuis le démarrage.
struct TestRenderer<F> {
    render: F,
    frame_number: usize,
}

impl<F: FnMut(&RenderFrame, usize) -> Result<(), GameError>> Renderer for TestRenderer<F> {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.frame_number += 1;
        (self.render)(frame, self.frame_number - 1)
    }
}

/// Dessine quelques frames sans jamais attendre le GPU de soi-même, puis attend qu'il ait tout fini.
fn draw_frames(context: Context, count: usize, render: impl FnMut(&RenderFrame, usize) -> Result<(), GameError> + 'static) -> Result<(), CoreError> {
    let mut presenter = Presenter::new(context, &DESCRIPTION, Box::new(|_| Ok(Box::new(TestRenderer { render, frame_number: 0 }))))?;
    for _ in 0..count {
        presenter.draw(64, 48, &SceneView::default())?;
    }
    drop(presenter);
    assert_no_validation_message();
    Ok(())
}

/// Ce que le shader lirait pour un objet. `NoUninit` garantit qu'il n'y a pas de trou entre les champs.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, NoUninit)]
struct Object {
    world_from_model: Mat4,
    color: [f32; 4],
}

impl Object {
    fn new(index: usize) -> Self {
        Self { world_from_model: Mat4::from_translation(Vec3::X * index as f32), color: [index as f32; 4] }
    }
}

/// Le CPU prépare une frame pendant que le GPU lit la précédente : aucune ne doit voir les données d'une autre.
#[test]
fn sends_new_data_with_each_frame() -> Result<(), CoreError> {
    const FRAMES: usize = 8;
    const SIZE: u64 = size_of::<Object>() as u64;

    let Some(context) = create_context()? else { return Ok(()) };
    let mut result = Buffer::new(context.device(), &BufferDescription::new(FRAMES as u64 * SIZE, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    result.map()?;
    let result = Rc::new(result);
    let destination = result.clone();

    let render = move |frame: &RenderFrame, number: usize| {
        let object = frame.arena.push(&[Object::new(number)])?;
        let region = VkBufferCopy { src_offset: object.offset, dst_offset: number as u64 * SIZE, size: object.size };
        frame.commands.transfer_buffer_to_buffer(object.buffer, &destination, &region)?;
        // Rend la copie visible au CPU.
        frame.commands.buffer_barrier(
            &destination,
            (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT),
            (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT),
        );
        Ok(())
    };
    draw_frames(context, FRAMES, render)?;

    let expected: Vec<_> = (0..FRAMES).map(Object::new).collect();
    assert_eq!(result.read()?, bytemuck::cast_slice::<Object, u8>(&expected));
    Ok(())
}

/// Un shader peut lire chaque morceau séparément, et une liste vide ne demande pas de cas particulier.
#[test]
fn gives_each_push_its_own_place() -> Result<(), CoreError> {
    let Some(context) = create_context()? else { return Ok(()) };
    let layout = DescriptorSetLayout::new(context.device(), &[VkDescriptorSetLayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT)])?;
    let pool = DescriptorPool::new(context.device(), &DescriptorPoolDescription::default())?;
    let set = pool.allocate_descriptor_set(&layout)?;

    let render = move |frame: &RenderFrame, _: usize| {
        let place = |slice: &FrameSlice| (slice.offset, slice.size);

        let camera = frame.arena.push(&[Mat4::IDENTITY])?;
        let indices = frame.arena.push(&[0u16, 1, 2])?;
        let no_object = frame.arena.push::<Object>(&[])?;
        let objects = frame.arena.push(&[Object::new(0); 4])?;
        assert_eq!([place(&camera), place(&indices), place(&no_object), place(&objects)], [(0, 64), (256, 6), (512, 0), (768, 320)]);

        // Aucune commande ne se sert de ce set : le modifier à chaque frame est permis. Sinon, il en faudrait un par frame en vol.
        set.link(0, &no_object)?;
        set.link(0, &objects)?;
        Ok(())
    };
    // La troisième frame reprend le buffer de la première, depuis le début.
    draw_frames(context, 3, render)
}

#[test]
fn grows_when_a_frame_needs_more() -> Result<(), CoreError> {
    let Some(context) = create_context()? else { return Ok(()) };
    draw_frames(context, 3, |frame, number| {
        let small = frame.arena.push(&[1u32])?;
        let large = frame.arena.push(&vec![2u8; 3 * FrameArena::INITIAL_SIZE as usize])?;
        let last = frame.arena.push(&[3u32])?;

        let content = |slice: &FrameSlice| slice.buffer.read().map(|bytes| bytes[slice.offset as usize..(slice.offset + slice.size) as usize].to_vec());
        assert_eq!(content(&small)?, 1u32.to_ne_bytes(), "agrandir ne déplace pas ce qui est déjà écrit");
        assert!(content(&large)?.iter().all(|byte| *byte == 2));
        assert_eq!(content(&last)?, 3u32.to_ne_bytes());

        // Chaque frame en vol grandit une fois. Ensuite, le grand buffer suffit pour tout.
        let same_buffer = std::ptr::eq(small.buffer, large.buffer);
        assert_eq!(same_buffer, number >= FRAMES_IN_FLIGHT);
        Ok(())
    })
}

#[test]
fn shrinks_after_an_exceptional_frame() -> Result<(), CoreError> {
    const PEAK: usize = 40 * FrameArena::INITIAL_SIZE as usize;
    const FRAMES: usize = 300;

    let Some(context) = create_context()? else { return Ok(()) };
    draw_frames(context, FRAMES, |frame, number| {
        if number < FRAMES_IN_FLIGHT {
            frame.arena.push(&vec![0u8; PEAK])?;
        }
        let size = frame.arena.push(&[1u32])?.buffer.size();
        // Un peu plus tard, la mémoire est toujours là : un autre pic ne coûterait rien.
        if number == 2 * FRAMES_IN_FLIGHT {
            assert!(size >= PEAK as u64);
        }
        if number >= FRAMES - FRAMES_IN_FLIGHT {
            assert_eq!(size, FrameArena::INITIAL_SIZE);
        }
        Ok(())
    })
}
