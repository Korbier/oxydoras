// clippy craint une faute de frappe : ici, une liste d'une seule partie est bien ce qu'on veut.
#![allow(clippy::single_range_in_vec_init)]

use std::ops::Range;

/// Partage un tableau entre plusieurs propriétaires. Ne connaît que des places, pas ce qu'elles contiennent.
#[derive(Debug)]
pub(in crate::rendering) struct RangeAllocator {
    capacity: u32,
    /// Les parties libres, dans l'ordre et jamais collées l'une à l'autre.
    free: Vec<Range<u32>>,
}

impl RangeAllocator {
    pub(in crate::rendering) fn new(capacity: u32) -> Self {
        Self { capacity, free: vec![0..capacity] }
    }

    /// Grandit quand la place manque : au tableau de suivre.
    pub(in crate::rendering) fn capacity(&self) -> u32 {
        self.capacity
    }

    /// Prend la première partie libre assez grande. Au moins doublée, la capacité ne grandit que rarement.
    pub(in crate::rendering) fn allocate(&mut self, length: u32) -> Range<u32> {
        let index = match self.free.iter().position(|free| free.len() >= length as usize) {
            Some(index) => index,
            None => {
                let added = self.capacity.max(length);
                self.free(self.capacity..self.capacity + added);
                self.capacity += added;
                self.free.len() - 1 // la fin du tableau
            }
        };
        let free = &mut self.free[index];
        let allocated = free.start..free.start + length;
        free.start = allocated.end;
        if free.start == free.end {
            self.free.remove(index);
        }
        allocated
    }

    /// Rend une partie, et la réunit avec ses voisines libres : sans cela, il ne resterait que des miettes.
    pub(in crate::rendering) fn free(&mut self, range: Range<u32>) {
        let index = self.free.partition_point(|free| free.start < range.start);
        self.free.insert(index, range);
        if self.free.get(index + 1).is_some_and(|next| next.start == self.free[index].end) {
            self.free[index].end = self.free.remove(index + 1).end;
        }
        if index > 0 && self.free[index - 1].end == self.free[index].start {
            self.free[index - 1].end = self.free.remove(index).end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_what_is_freed() {
        let mut allocator = RangeAllocator::new(100);
        let ranges = [30, 30, 40].map(|length| allocator.allocate(length));
        assert_eq!(ranges, [0..30, 30..60, 60..100]);
        assert!(allocator.free.is_empty());

        // Rendues dans le désordre, les deux premières ne forment plus qu'une seule partie.
        allocator.free(30..60);
        allocator.free(0..30);
        assert_eq!(allocator.free, [0..60]);
        assert_eq!(allocator.allocate(50), 0..50);
        assert_eq!(allocator.capacity(), 100);

        allocator.free(60..100);
        allocator.free(0..50);
        assert_eq!(allocator.free, [0..100]);
    }

    #[test]
    fn grows_when_nothing_is_large_enough() {
        let mut allocator = RangeAllocator::new(10);
        allocator.allocate(6);
        // Les 4 places de la fin servent aussi.
        assert_eq!(allocator.allocate(12), 6..18);
        assert_eq!(allocator.capacity(), 22);
        // Un très gros morceau, d'un seul coup.
        assert_eq!(allocator.allocate(1000), 18..1018);
        assert_eq!(allocator.free, [1018..1022]);
    }
}
