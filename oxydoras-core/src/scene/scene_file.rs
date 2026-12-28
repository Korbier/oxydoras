use std::collections::HashMap;
use std::error::Error;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::Path;
use bevy_ecs::prelude::{ChildOf, Component, Entity, Name, World};
use glam::{EulerRot, Quat, Vec3};
use serde::Deserialize;
use crate::rendering::asset::{Assets, Material};
use crate::error::CoreError;
use crate::rendering::mesh::Shape;
use crate::scene::{Appearance, Camera, Hidden, Light, LightKind, Projection, Transform};

/// Une scène lue dans un fichier TOML : une caméra de départ, une lumière ambiante et des entités.
///
/// ```toml
/// ambient_light = [0.03, 0.03, 0.03]
///
/// [camera]
/// position = [0, 6, 12]
/// target = [0, 0, 0]      # le point qu'elle regarde
///
/// [[entities]]
/// name = "mech"
/// translation = [2, 0, 0]
///
/// [[entities]]
/// name = "turret"
/// parent = "mech"         # le suit partout
/// translation = [0, 1.5, 0]
/// rotation = [0, 90, 0]   # en degrés
/// shape = "cube"
/// color = [0.8, 0.2, 0.2]
///
/// [[entities]]
/// parent = "turret"
/// translation = [0, 0.5, 0]
/// light = { kind = "spot", color = [1, 0.9, 0.7], intensity = 40, range = 15, angle = 20 }
/// ```
///
/// Tout est facultatif, sauf `position` et `target` dans `[camera]`. Un nom inconnu est refusé, comme dans la
/// [configuration](crate::application::config).
///
/// | Dans `[[entities]]` | Sens | Si absent |
/// | --- | --- | --- |
/// | `name` | Unique dans le fichier. Sert à `parent`, et au jeu pour retrouver l'entité | Sans nom |
/// | `parent` | Le nom d'une autre entité, placée avant ou après | Aucun |
/// | `translation` | En mètres, par rapport au parent | `[0, 0, 0]` |
/// | `rotation` | En degrés, autour des axes X, Y et Z de l'entité, l'un après l'autre | `[0, 0, 0]` |
/// | `scale` | Une taille par axe | `[1, 1, 1]` |
/// | `shape` | `triangle`, `square`, `cube` ou `sphere` | Rien à dessiner |
/// | `color` | Rouge, vert, bleu, de 0 à 1 | Blanc |
/// | `metallic`, `roughness`, `emissive` | Comme dans [`Material`] | `0`, `0.5`, `[0, 0, 0]` |
/// | `light` | Une [`Light`], à la place de l'entité et tournée comme elle | Aucune |
/// | `hidden` | Cache l'entité et ses enfants | `false` |
///
/// | Dans `light` | Sens | Si absent |
/// | --- | --- | --- |
/// | `kind` | `directional`, `point` ou `spot` | Obligatoire |
/// | `color` | Rouge, vert, bleu, de 0 à 1 | Blanc |
/// | `intensity` | Multiplie la couleur | `1` |
/// | `range` | En mètres. Pour `point` et `spot` | Obligatoire pour ces deux-là |
/// | `angle` | Entre l'axe du cône et son bord, en degrés. Pour `spot` | Obligatoire pour lui |
/// | `inner_angle` | Entre l'axe et l'endroit où la lumière commence à faiblir, en degrés. Pour `spot` | 80 % de `angle` |
///
/// Dans `[camera]`, `vertical_fov` (en degrés), `near` et `far` règlent la [`Projection`].
///
/// ```no_run
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::error::CoreError;
/// use oxydoras_core::scene::{Scene, SceneFile};
///
/// fn load_level(scene: &mut Scene, assets: &Assets) -> Result<(), CoreError> {
///     let level = SceneFile::load("level.toml")?.spawn(scene.world_mut(), assets);
///
///     // Le fichier dit où sont les choses. Le jeu leur ajoute ses propres composants, comme ceux que lisent ses systèmes.
///     let turret = level.entity("turret")?;
///
///     scene.world_mut().despawn(level.root()); // quitter le niveau : tout part d'un coup
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SceneFile {
    camera: Option<Camera>,
    ambient_light: Vec3,
    entities: Vec<EntityDescription>,
}

/// Une entité vérifiée, prête à être créée.
#[derive(Debug, Clone, PartialEq)]
struct EntityDescription {
    name: Option<String>,
    /// Sa place dans `SceneFile::entities`.
    parent: Option<usize>,
    transform: Transform,
    shape: Option<(Shape, Material)>,
    light: Option<Light>,
    hidden: bool,
}

impl SceneFile {
    /// Lit et vérifie le fichier. Rien n'est encore créé : une erreur laisse la scène en cours intacte.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, CoreError> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|cause| CoreError::SceneFileError { path: path.to_path_buf(), cause })?;
        let toml: SceneToml = toml::from_str(&content).map_err(|cause| CoreError::SceneInvalidToml { path: path.to_path_buf(), cause: Box::new(cause) })?;
        Self::check(toml).map_err(|cause| CoreError::SceneInvalidContent { path: path.to_path_buf(), cause })
    }

    /// `None` si le fichier n'en décrit pas. Les caméras restent au jeu : voir [`Cameras`](crate::scene::Cameras).
    pub fn camera(&self) -> Option<Camera> {
        self.camera
    }

    /// La lumière ambiante, à mettre dans [`SceneView::ambient_light`](crate::scene::SceneView::ambient_light). Noire si le fichier n'en parle pas.
    pub fn ambient_light(&self) -> Vec3 {
        self.ambient_light
    }

    /// Crée les entités. Celles de même aspect partagent un matériau. Un même fichier peut servir plusieurs fois : chaque appel crée les siennes.
    pub fn spawn(&self, world: &mut World, assets: &Assets) -> SpawnedScene {
        let root = world.spawn(Name::new("scene")).id();
        // D'abord toutes les entités : un parent peut venir après son enfant.
        let entities: Vec<_> = self.entities.iter().map(|_| world.spawn_empty().id()).collect();

        let mut names = HashMap::new();
        for (description, &entity) in self.entities.iter().zip(&entities) {
            let parent = description.parent.map_or(root, |parent| entities[parent]);
            let mut entity = world.entity_mut(entity);
            entity.insert((description.transform, ChildOf(parent)));
            if let Some((shape, material)) = description.shape {
                entity.insert(Appearance::new(assets.meshes.shape(shape), assets.materials.shared(material)));
            }
            if let Some(light) = description.light {
                entity.insert(light);
            }
            if description.hidden {
                entity.insert(Hidden);
            }
            if let Some(name) = &description.name {
                entity.insert(Name::new(name.clone()));
                names.insert(name.clone(), entity.id());
            }
        }
        SpawnedScene { root, names }
    }

    fn check(toml: SceneToml) -> Result<Self, SceneProblem> {
        let mut names = HashMap::new();
        for (index, entity) in toml.entities.iter().enumerate() {
            if let Some(name) = &entity.name
                && names.insert(name.clone(), index).is_some()
            {
                return Err(SceneProblem::DuplicateName { name: name.clone() });
            }
        }

        let camera = toml.camera.map(CameraToml::check).transpose()?;
        let ambient_light = toml.ambient_light;
        require(is_bright(ambient_light), || "scène".to_string(), "ambient_light", NOT_BRIGHT)?;
        let entities = toml.entities.into_iter().enumerate().map(|(index, entity)| entity.check(index, &names)).collect::<Result<Vec<_>, _>>()?;
        refuse_loops(&entities)?;
        Ok(Self { camera, ambient_light: ambient_light.into(), entities })
    }
}

/// Une entité qui descend d'elle-même n'aurait de place nulle part.
fn refuse_loops(entities: &[EntityDescription]) -> Result<(), SceneProblem> {
    // Pour chaque entité, d'où partait la remontée qui l'a vue. Aucune n'est parcourue deux fois.
    let mut seen_from = vec![None; entities.len()];
    for start in 0..entities.len() {
        let mut current = start;
        while seen_from[current].is_none() {
            seen_from[current] = Some(start);
            let Some(parent) = entities[current].parent else { break };
            if seen_from[parent] == Some(start) {
                return Err(SceneProblem::ParentLoop { entity: label(entities[parent].name.as_deref(), parent) });
            }
            current = parent;
        }
    }
    Ok(())
}

/// Les entités créées par [`SceneFile::spawn`]. C'est aussi un composant, que la racine d'un [`Model`](crate::scene::Model) reçoit avec ses enfants.
#[derive(Component, Debug, Clone)]
pub struct SpawnedScene {
    pub(super) root: Entity,
    pub(super) names: HashMap<String, Entity>,
}

impl SpawnedScene {
    /// Le parent de toutes les entités du fichier. La détruire les détruit toutes ; lui donner un [`Transform`] les déplace toutes.
    pub fn root(&self) -> Entity {
        self.root
    }

    /// L'entité qui porte ce nom dans le fichier. Le jeu a pu la détruire depuis.
    pub fn entity(&self, name: &str) -> Result<Entity, CoreError> {
        self.names.get(name).copied().ok_or_else(|| CoreError::SceneUnknownEntity { name: name.to_string() })
    }
}

/// Ce qui ne va pas dans un fichier de scène, alors que son TOML est correct.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneProblem {
    DuplicateName {
        name: String,
    },
    UnknownParent {
        entity: String,
        parent: String,
    },
    /// L'entité descend d'elle-même.
    ParentLoop {
        entity: String,
    },
    InvalidValue {
        /// L'entité, la caméra ou la scène.
        owner: String,
        field: &'static str,
        reason: &'static str,
    },
}

impl Display for SceneProblem {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            SceneProblem::DuplicateName { name } => write!(f, "deux entités s'appellent « {name} »"),
            SceneProblem::UnknownParent { entity, parent } => write!(f, "{entity} : son parent « {parent} » n'existe pas"),
            SceneProblem::ParentLoop { entity } => write!(f, "{entity} descend d'elle-même : ses parents forment une boucle"),
            SceneProblem::InvalidValue { owner, field, reason } => write!(f, "{owner}, {field} : {reason}"),
        }
    }
}

impl Error for SceneProblem {}

/// De quoi retrouver l'entité dans le fichier, même sans nom.
fn label(name: Option<&str>, index: usize) -> String {
    match name {
        Some(name) => format!("entité « {name} »"),
        None => format!("entité n° {} du fichier", index + 1),
    }
}

/// Le fichier, tel qu'il est écrit.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneToml {
    camera: Option<CameraToml>,
    #[serde(default)]
    ambient_light: [f32; 3],
    #[serde(default)]
    entities: Vec<EntityToml>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CameraToml {
    position: [f32; 3],
    target: [f32; 3],
    /// En degrés.
    vertical_fov: Option<f32>,
    near: Option<f32>,
    far: Option<f32>,
}

impl CameraToml {
    fn check(self) -> Result<Camera, SceneProblem> {
        let require = |valid, field, reason| require(valid, || "caméra".to_string(), field, reason);
        require(is_finite(self.position), "position", NOT_FINITE)?;
        require(is_finite(self.target), "target", NOT_FINITE)?;
        require(self.position != self.target, "target", "doit être ailleurs que la caméra")?;

        let default = Projection::default();
        let projection = Projection {
            vertical_fov: self.vertical_fov.map_or(default.vertical_fov, f32::to_radians),
            near: self.near.unwrap_or(default.near),
            far: self.far.unwrap_or(default.far),
        };
        require(projection.vertical_fov > 0.0 && projection.vertical_fov < PI, "vertical_fov", "doit être entre 0 et 180 degrés")?;
        require(projection.near > 0.0, "near", "doit être plus grand que 0")?;
        require(projection.far > projection.near && projection.far.is_finite(), "far", "doit être plus grand que near")?;

        let mut camera = Camera { projection, ..Camera::new(self.position.into()) };
        camera.look_at(self.target.into());
        Ok(camera)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntityToml {
    name: Option<String>,
    parent: Option<String>,
    #[serde(default)]
    translation: [f32; 3],
    /// En degrés.
    #[serde(default)]
    rotation: [f32; 3],
    #[serde(default = "unit_scale")]
    scale: [f32; 3],
    shape: Option<Shape>,
    color: Option<[f32; 3]>,
    metallic: Option<f32>,
    roughness: Option<f32>,
    emissive: Option<[f32; 3]>,
    light: Option<LightToml>,
    #[serde(default)]
    hidden: bool,
}

fn unit_scale() -> [f32; 3] {
    [1.0; 3]
}

impl EntityToml {
    fn check(self, index: usize, names: &HashMap<String, usize>) -> Result<EntityDescription, SceneProblem> {
        let owner = || label(self.name.as_deref(), index);
        let require = |valid, field, reason| require(valid, owner, field, reason);
        require(is_finite(self.translation), "translation", NOT_FINITE)?;
        require(is_finite(self.rotation), "rotation", NOT_FINITE)?;
        require(is_finite(self.scale), "scale", NOT_FINITE)?;
        for (field, is_set) in [("color", self.color.is_some()), ("metallic", self.metallic.is_some()), ("roughness", self.roughness.is_some()), ("emissive", self.emissive.is_some())] {
            require(!is_set || self.shape.is_some(), field, "ne sert à rien sans shape")?;
        }
        let default = Material::default();
        let material = Material {
            base_color: self.color.map_or(default.base_color, Vec3::from),
            metallic: self.metallic.unwrap_or(default.metallic),
            roughness: self.roughness.unwrap_or(default.roughness),
            emissive: self.emissive.map_or(default.emissive, Vec3::from),
            ..default
        };
        require(is_color(material.base_color.into()), "color", NOT_A_COLOR)?;
        require((0.0..=1.0).contains(&material.metallic), "metallic", "doit être entre 0 et 1")?;
        require((0.0..=1.0).contains(&material.roughness), "roughness", "doit être entre 0 et 1")?;
        require(is_bright(material.emissive.into()), "emissive", NOT_BRIGHT)?;
        let light = self.light.as_ref().map(|light| light.check(owner)).transpose()?;

        let parent = match &self.parent {
            Some(parent) => Some(*names.get(parent).ok_or_else(|| SceneProblem::UnknownParent { entity: owner(), parent: parent.clone() })?),
            None => None,
        };
        let [x, y, z] = self.rotation.map(f32::to_radians);
        let transform = Transform {
            translation: self.translation.into(),
            rotation: Quat::from_euler(EulerRot::XYZ, x, y, z),
            scale: self.scale.into(),
        };
        let shape = self.shape.map(|shape| (shape, material));
        Ok(EntityDescription { parent, transform, shape, light, hidden: self.hidden, name: self.name })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LightToml {
    kind: LightKindToml,
    color: Option<[f32; 3]>,
    intensity: Option<f32>,
    range: Option<f32>,
    /// En degrés, comme `inner_angle`.
    angle: Option<f32>,
    inner_angle: Option<f32>,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum LightKindToml {
    Directional,
    Point,
    Spot,
}

impl LightToml {
    fn check(&self, owner: impl Fn() -> String) -> Result<Light, SceneProblem> {
        let require = |valid, field, reason| require(valid, &owner, field, reason);
        let color = self.color.unwrap_or([1.0; 3]);
        let intensity = self.intensity.unwrap_or(1.0);
        require(is_color(color), "light.color", NOT_A_COLOR)?;
        require(intensity >= 0.0 && intensity.is_finite(), "light.intensity", "doit être un vrai nombre, 0 ou plus")?;

        // Une valeur sans effet est sans doute une erreur de `kind` : le dire, au lieu de l'ignorer.
        let has_range = self.kind != LightKindToml::Directional;
        let has_cone = self.kind == LightKindToml::Spot;
        require(has_range || self.range.is_none(), "light.range", "ne sert à rien pour directional, qui éclaire partout")?;
        require(has_cone || self.angle.is_none(), "light.angle", "ne sert que pour spot")?;
        require(has_cone || self.inner_angle.is_none(), "light.inner_angle", "ne sert que pour spot")?;

        // Obligatoire quand elle sert : aucune portée ne convient à toutes les lumières.
        let range = self.range.unwrap_or(0.0);
        require(!has_range || (range > 0.0 && range.is_finite()), "light.range", "obligatoire pour point et spot : une distance en mètres, plus grande que 0")?;
        let angle = self.angle.unwrap_or(0.0).to_radians();
        require(!has_cone || (angle > 0.0 && angle <= FRAC_PI_2), "light.angle", "obligatoire pour spot : plus de 0, et 90 degrés au plus")?;

        let color = color.into();
        let mut light = match self.kind {
            LightKindToml::Directional => Light::directional(color, intensity),
            LightKindToml::Point => Light::point(color, intensity, range),
            LightKindToml::Spot => Light::spot(color, intensity, range, angle),
        };
        if let (LightKind::Spot { inner_angle, .. }, Some(degrees)) = (&mut light.kind, self.inner_angle) {
            *inner_angle = degrees.to_radians();
            require((0.0..=angle).contains(inner_angle), "light.inner_angle", "doit être entre 0 et angle")?;
        }
        Ok(light)
    }
}

const NOT_A_COLOR: &str = "chaque valeur va de 0 à 1, et non de 0 à 255";

fn is_color(values: [f32; 3]) -> bool {
    values.iter().all(|value| (0.0..=1.0).contains(value))
}

/// Une quantité de lumière peut dépasser 1.
const NOT_BRIGHT: &str = "doit être faite de vrais nombres, 0 ou plus";

fn is_bright(values: [f32; 3]) -> bool {
    is_finite(values) && values.iter().all(|value| *value >= 0.0)
}

/// TOML accepte `nan` et `inf`.
const NOT_FINITE: &str = "doit être faite de vrais nombres";

fn is_finite(values: [f32; 3]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn require(valid: bool, owner: impl Fn() -> String, field: &'static str, reason: &'static str) -> Result<(), SceneProblem> {
    if valid { Ok(()) } else { Err(SceneProblem::InvalidValue { owner: owner(), field, reason }) }
}
