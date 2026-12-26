use glam::{Quat, Vec3, Vec4};
use crate::engine::services::asset_service::assets::node_tree::NodePose;

/// Clip d'animation glTF : un ensemble de canaux animant des propriétés de nœuds au cours du temps.
pub struct AnimationClip {
    pub name: Option<String>,
    /// Durée en secondes : plus grand temps de clé parmi tous les canaux.
    pub duration: f32,
    pub channels: Vec<AnimationChannel>,
}

impl AnimationClip {

    pub fn new(name: Option<String>, channels: Vec<AnimationChannel>) -> Self {
        let duration = channels.iter()
            .filter_map(|channel| channel.times.last().copied())
            .fold(0.0, f32::max);

        Self { name, duration, channels }
    }

    /// Applique tous les canaux du clip à `pose` pour l'instant `time` (secondes).
    /// Les nœuds non animés gardent la valeur déjà présente dans `pose`.
    /// Les canaux de poids (morph targets) sont ignorés pour l'instant.
    pub fn sample(&self, time: f32, pose: &mut [NodePose]) {
        for channel in &self.channels {
            if let Some(node_pose) = pose.get_mut(channel.target_node) {
                channel.apply(time, node_pose);
            }
        }
    }

}

/// Position de `time` parmi les clés d'un canal.
enum KeySegment {
    /// Avant la première clé, après la dernière, ou canal à clé unique.
    Clamped(usize),
    /// Entre les clés `index` et `index + 1`, `factor` dans [0, 1], `delta` en secondes.
    Between { index: usize, factor: f32, delta: f32 },
}

impl KeySegment {

    fn locate(times: &[f32], time: f32) -> Option<KeySegment> {
        let last = times.len().checked_sub(1)?;

        if time <= times[0] {
            return Some(KeySegment::Clamped(0));
        }
        if time >= times[last] {
            return Some(KeySegment::Clamped(last));
        }

        let index = times.partition_point(|&t| t <= time) - 1;
        let delta = times[index + 1] - times[index];
        let factor = if delta > 0.0 { (time - times[index]) / delta } else { 0.0 };
        Some(KeySegment::Between { index, factor, delta })
    }

}

fn hermite(p0: Vec4, m0: Vec4, p1: Vec4, m1: Vec4, t: f32) -> Vec4 {
    let t2 = t * t;
    let t3 = t2 * t;
    p0 * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + p1 * (-2.0 * t3 + 3.0 * t2) + m1 * (t3 - t2)
}

impl AnimationChannel {

    pub fn apply(&self, time: f32, pose: &mut NodePose) {
        let Some(segment) = KeySegment::locate(&self.times, time) else {
            return;
        };

        match &self.values {
            AnimationValues::Translation(values) => {
                let value = self.sample_vec4(&segment, |i| Vec4::from((values[i], 0.0)), |a, b, f| a.lerp(b, f));
                pose.translation = value.truncate();
            }
            AnimationValues::Scale(values) => {
                let value = self.sample_vec4(&segment, |i| Vec4::from((values[i], 0.0)), |a, b, f| a.lerp(b, f));
                pose.scale = value.truncate();
            }
            AnimationValues::Rotation(values) => {
                let value = self.sample_vec4(
                    &segment,
                    |i| Vec4::from_array(values[i].to_array()),
                    |a, b, f| Vec4::from_array(Quat::from_array(a.to_array()).slerp(Quat::from_array(b.to_array()), f).to_array()),
                );
                pose.rotation = Quat::from_array(value.to_array()).normalize();
            }
            AnimationValues::Weights { .. } => {}
        }
    }

    /// Échantillonne un canal en `Vec4` (les types plus petits sont complétés par 0).
    /// `value(i)` lit la valeur d'indice `i` dans le tableau brut, `linear` interpole entre deux valeurs.
    fn sample_vec4(&self, segment: &KeySegment, value: impl Fn(usize) -> Vec4, linear: impl Fn(Vec4, Vec4, f32) -> Vec4) -> Vec4 {

        let cubic = self.interpolation == AnimationInterpolation::CubicSpline;
        // En cubique, chaque clé occupe 3 entrées : tangente d'entrée, valeur, tangente de sortie.
        let in_tangent = |key: usize| value(key * 3);
        let key_value = |key: usize| if cubic { value(key * 3 + 1) } else { value(key) };
        let out_tangent = |key: usize| value(key * 3 + 2);

        match *segment {
            KeySegment::Clamped(key) => key_value(key),
            KeySegment::Between { index, factor, delta } => match self.interpolation {
                AnimationInterpolation::Step => key_value(index),
                AnimationInterpolation::Linear => linear(key_value(index), key_value(index + 1), factor),
                AnimationInterpolation::CubicSpline => hermite(
                    key_value(index),
                    out_tangent(index) * delta,
                    key_value(index + 1),
                    in_tangent(index + 1) * delta,
                    factor,
                ),
            },
        }
    }

}

pub struct AnimationChannel {
    /// Indice du nœud glTF ciblé. Il n'est exploitable que lorsque la hiérarchie de nœuds est conservée.
    pub target_node: usize,
    pub interpolation: AnimationInterpolation,
    /// Temps des clés en secondes, strictement croissants.
    pub times: Vec<f32>,
    pub values: AnimationValues,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnimationInterpolation {
    Step,
    Linear,
    CubicSpline,
}

/// Valeurs des clés selon la propriété animée.
///
/// Pour `AnimationInterpolation::CubicSpline`, chaque clé contient trois valeurs consécutives :
/// tangente d'entrée, valeur, tangente de sortie. Dans les autres cas, il y a une valeur par clé.
pub enum AnimationValues {
    Translation(Vec<Vec3>),
    Rotation(Vec<Quat>),
    Scale(Vec<Vec3>),
    /// Poids de morph targets, à raison de `target_count` poids par valeur de clé.
    Weights { target_count: usize, values: Vec<f32> },
}
