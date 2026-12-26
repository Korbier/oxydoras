use bevy_ecs::prelude::{Component, Resource};

/// Coordonnées, origine et étendue dans le plan XZ, exprimées en cases.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapChunkComponent {
    pub coordinates: [usize; 2],
    pub origin: [usize; 2],
    pub size: [usize; 2],
}

/// Descriptions ordonnées par ligne de chunks, sans copie des tuiles de MapGrid.
#[derive(Resource, Debug)]
pub struct MapChunks {
    pub data: Vec<MapChunkComponent>,
}
