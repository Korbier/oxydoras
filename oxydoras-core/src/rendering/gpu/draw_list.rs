use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::VkDrawIndexedIndirectCommand;
use crate::rendering::{MeshRange, RenderFrame};

/// Les dessins d'une passe. En indirect, le GPU les lit tous lui-même dans un buffer ; sinon, le CPU les lance un par un.
#[derive(Debug, Default)]
pub(in crate::rendering) struct DrawList {
    draws: Vec<VkDrawIndexedIndirectCommand>,
}

/// La taille d'un dessin dans le buffer, en octets.
const STRIDE: usize = size_of::<VkDrawIndexedIndirectCommand>();

impl DrawList {
    /// Ajoute un objet. Il rejoint le dessin précédent s'il a le même mesh et le numéro suivant.
    pub(in crate::rendering) fn push(&mut self, object: u32, mesh: MeshRange) {
        if let Some(last) = self.draws.last_mut()
            // Deux meshes n'ont jamais les mêmes indices.
            && last.first_index == mesh.first_index
            && last.first_instance + last.instance_count == object
        {
            last.instance_count += 1;
            return;
        }
        self.draws.push(VkDrawIndexedIndirectCommand {
            index_count: mesh.index_count,
            instance_count: 1,
            first_index: mesh.first_index,
            vertex_offset: mesh.vertex_offset,
            first_instance: object,
        });
    }

    pub(in crate::rendering) fn record(&self, frame: &RenderFrame) -> Result<(), VkError> {
        // Vulkan interdit un `first_instance` non nul en indirect quand le GPU ne le propose pas : il faut alors s'en passer tout à fait.
        let device = frame.arena.device;
        if !device.can_draw_indirect() {
            for draw in &self.draws {
                frame.commands.draw_indexed(draw.index_count, draw.instance_count, draw.first_index, draw.vertex_offset, draw.first_instance);
            }
            return Ok(());
        }
        if self.draws.is_empty() {
            return Ok(());
        }

        // Les cinq champs de la structure, dans l'ordre : l'arène ne prend que des types connus de bytemuck.
        let words: Vec<[u32; STRIDE / 4]> = self.draws.iter().map(|draw| [draw.index_count, draw.instance_count, draw.first_index, draw.vertex_offset.cast_unsigned(), draw.first_instance]).collect();
        let slice = frame.arena.push(&words)?;
        let max_count = device.physical_device().properties().limits.max_draw_indirect_count;
        for (first, count) in batches(self.draws.len() as u32, max_count) {
            frame.commands.draw_indexed_indirect(slice.buffer, slice.offset + u64::from(first) * STRIDE as u64, count, STRIDE as u32);
        }
        Ok(())
    }
}

/// Un GPU peut limiter le nombre de dessins par commande. Donne le premier dessin de chaque commande, et combien elle en lance.
fn batches(count: u32, max_count: u32) -> impl Iterator<Item = (u32, u32)> {
    let max_count = max_count.max(1);
    (0..count.div_ceil(max_count)).map(move |batch| {
        let first = batch * max_count;
        (first, max_count.min(count - first))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: MeshRange = MeshRange { first_index: 0, index_count: 3, vertex_offset: 0 };
    const B: MeshRange = MeshRange { first_index: 3, index_count: 6, vertex_offset: 3 };

    #[test]
    fn groups_the_objects_that_follow_each_other() {
        let mut list = DrawList::default();
        // L'objet 4 n'a plus de mesh : 3 et 5 ne peuvent pas être dessinés ensemble.
        for (object, mesh) in [(0, A), (1, A), (2, B), (3, A), (5, A)] {
            list.push(object, mesh);
        }
        let draws: Vec<_> = list.draws.iter().map(|draw| (draw.first_index, draw.first_instance, draw.instance_count)).collect();
        assert_eq!(draws, [(0, 0, 2), (3, 2, 1), (0, 3, 1), (0, 5, 1)]);
    }

    #[test]
    fn respects_the_limit_of_the_gpu() {
        assert_eq!(batches(5, 2).collect::<Vec<_>>(), [(0, 2), (2, 2), (4, 1)]);
        assert_eq!(batches(4, 2).collect::<Vec<_>>(), [(0, 2), (2, 2)]);
        assert_eq!(batches(5, u32::MAX).collect::<Vec<_>>(), [(0, 5)]);
        assert_eq!(batches(0, 2).count(), 0);
    }
}
