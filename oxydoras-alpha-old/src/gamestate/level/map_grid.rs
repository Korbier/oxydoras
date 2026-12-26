use bevy_ecs::prelude::Resource;

use crate::gamestate::level::level_file::Map;
use crate::gamestate::level::level_validation_error::LevelValidationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Floor,
    Wall,
}

/// Grille du niveau dans le plan XZ, stockée ligne par ligne.
/// Une case Wall comprend aussi le sol sous le mur.
#[derive(Resource, Debug)]
pub struct MapGrid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl MapGrid {
    pub fn from_map(map: &Map) -> Result<Self, LevelValidationError> {
        let invalid = LevelValidationError::MapError;
        if map.size.contains(&0) {
            return Err(invalid("les dimensions doivent etre non nulles".into()));
        }

        let width =
            usize::try_from(map.size[0]).map_err(|_| invalid("largeur hors limites".into()))?;
        let height =
            usize::try_from(map.size[1]).map_err(|_| invalid("hauteur hors limites".into()))?;
        width
            .checked_mul(height)
            .filter(|&count| count <= isize::MAX as usize / size_of::<Tile>())
            .ok_or_else(|| invalid("dimensions trop grandes pour indexer la grille".into()))?;

        if map.tiles.len() != height {
            return Err(invalid(format!(
                "nombre de lignes invalide : attendu {height}, obtenu {}",
                map.tiles.len()
            )));
        }

        let mut tiles = Vec::new();
        for (z, row) in map.tiles.iter().enumerate() {
            let length = row.chars().count();
            if length != width {
                return Err(invalid(format!(
                    "ligne {} : largeur attendue {width}, obtenue {length}",
                    z + 1
                )));
            }

            for (x, character) in row.chars().enumerate() {
                tiles.push(match character {
                    '.' => Tile::Floor,
                    '#' => Tile::Wall,
                    _ => return Err(invalid(format!(
                        "ligne {}, colonne {} : caractere inconnu {character:?}, attendu '.' ou '#'",
                        z + 1, x + 1
                    ))),
                });
            }
        }

        Ok(Self {
            width,
            height,
            tiles,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// La première ligne correspond à z = 0 et son premier caractère à x = 0.
    pub fn tile(&self, x: usize, z: usize) -> Option<Tile> {
        if x >= self.width || z >= self.height {
            return None;
        }
        self.tiles.get(z * self.width + x).copied()
    }
}
