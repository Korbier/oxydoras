use bevy_ecs::prelude::Component;
use glam::{Mat4, Vec3};
use crate::scene::Transform;

/// Une lumière, posée sur une entité. Sa place et sa direction viennent du [`Transform`] : attachée à un mech avec `ChildOf`, elle le suit.
/// Sans rotation, elle éclaire vers -Z, comme une caméra.
///
/// ```
/// use std::f32::consts::FRAC_PI_2;
/// use bevy_ecs::prelude::ChildOf;
/// use oxydoras_core::glam::{Quat, Vec3};
/// use oxydoras_core::scene::{Light, Scene, Transform};
///
/// let mut scene = Scene::new();
/// let world = scene.world_mut();
/// let down = Quat::from_rotation_x(-FRAC_PI_2);
/// world.spawn((Light::directional(Vec3::ONE, 1.0), Transform::default().with_rotation(down))); // un soleil à midi
///
/// let mech = world.spawn(Transform::default()).id();
/// world.spawn((Light::spot(Vec3::ONE, 40.0, 15.0, 0.3), Transform::from_translation(Vec3::Y * 2.0), ChildOf(mech))); // son phare
/// ```
///
/// Une lumière ne se voit pas elle-même : pour montrer une ampoule, ajouter une [`Appearance`](crate::scene::Appearance) avec un matériau
/// [`emissive`](crate::rendering::asset::Material::emissive). [`Hidden`](crate::scene::Hidden) l'éteint, comme il cache un objet.
///
/// Les objets ne font pas encore d'ombre : la lumière traverse les murs.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform)]
pub struct Light {
    /// Rouge, vert, bleu, de 0 à 1.
    pub color: Vec3,

    /// Multiplie `color`. Pour une lumière directionnelle, la lumière reçue partout ; pour les autres, celle reçue à un mètre.
    pub intensity: f32,

    pub kind: LightKind,
}

/// Les trois sortes de lumières. L'échelle du [`Transform`] ne change ni les portées, ni les angles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightKind {
    /// Le soleil : si loin que ses rayons sont parallèles, et aussi forts partout. Sa place ne compte pas, seulement sa direction.
    Directional,

    /// Une ampoule, qui éclaire dans toutes les directions. Deux fois plus loin, quatre fois moins de lumière, jusqu'à zéro à `range`.
    Point {
        /// En mètres. À 0, elle n'éclaire rien.
        range: f32,
    },

    /// Un phare : une ampoule qui n'éclaire que dans un cône.
    Spot {
        /// En mètres. À 0, il n'éclaire rien.
        range: f32,

        /// Entre l'axe du cône et l'endroit où la lumière commence à faiblir, en radians.
        inner_angle: f32,

        /// Entre l'axe du cône et son bord, où il n'y a plus de lumière. En radians, jusqu'à π/2.
        outer_angle: f32,
    },
}

impl Light {
    pub fn directional(color: Vec3, intensity: f32) -> Self {
        Self { color, intensity, kind: LightKind::Directional }
    }

    /// `range` : la portée, en mètres.
    pub fn point(color: Vec3, intensity: f32, range: f32) -> Self {
        Self { color, intensity, kind: LightKind::Point { range } }
    }

    /// Un cône au bord un peu flou. `angle` : entre son axe et son bord, en radians. Pour un autre bord, remplir [`LightKind::Spot`].
    pub fn spot(color: Vec3, intensity: f32, range: f32, angle: f32) -> Self {
        Self { color, intensity, kind: LightKind::Spot { range, inner_angle: angle * 0.8, outer_angle: angle } }
    }

    /// Faux si un nombre est infini ou n'en est pas un.
    pub(super) fn is_finite(&self) -> bool {
        let of_kind = match self.kind {
            LightKind::Directional => true,
            LightKind::Point { range } => range.is_finite(),
            LightKind::Spot { range, inner_angle, outer_angle } => range.is_finite() && inner_angle.is_finite() && outer_angle.is_finite(),
        };
        self.color.is_finite() && self.intensity.is_finite() && of_kind
    }
}

/// Une lumière, à sa place dans le monde.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightView {
    pub position: Vec3,

    /// Vers où elle éclaire, de longueur 1.
    pub direction: Vec3,

    pub light: Light,
}

impl LightView {
    pub(super) fn new(world_from_light: &Mat4, light: Light) -> Self {
        // Une échelle à 0 efface la direction : en garder une valable, pour ne pas envoyer de NaN au shader.
        let direction = world_from_light.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        Self { position: world_from_light.w_axis.truncate(), direction, light }
    }
}
