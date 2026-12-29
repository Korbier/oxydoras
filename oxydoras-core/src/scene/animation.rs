use std::ops::{Add, Mul};
use std::time::Duration;
use bevy_ecs::prelude::{Component, Entity, Has, Query, World};
use bevy_ecs::system::SystemState;
use glam::{Quat, Vec3};
use tracing::warn;
use crate::scene::model::AwaitedModel;
use crate::scene::{Model, Transform};

/// Un mouvement lu dans un fichier glTF : « marcher », « saluer ». Un [`AnimationPlayer`] le joue.
///
/// C'est une liste de pistes. Chacune donne la position, la rotation ou la taille d'un nœud à certains instants, ses « clés ». Entre deux clés, la
/// valeur est calculée.
#[derive(Debug, Clone, PartialEq)]
pub struct Animation {
    pub(super) name: String,
    pub(super) duration: f32,
    pub(super) tracks: Vec<Track>,
}

/// Les clés d'une propriété d'un nœud.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Track {
    /// Sa place dans la liste des nœuds du modèle.
    pub node: usize,
    pub values: TrackValues,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum TrackValues {
    Translation(Keys<Vec3>),
    Rotation(Keys<Quat>),
    Scale(Keys<Vec3>),
}

/// Comment passer d'une clé à la suivante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Interpolation {
    /// Garde la valeur jusqu'à la clé suivante, puis y saute.
    Step,
    /// À vitesse constante.
    Linear,
    /// En suivant une courbe. Chaque clé a alors trois valeurs : la pente à l'arrivée, la valeur elle-même, et la pente au départ.
    CubicSpline,
}

impl Interpolation {
    pub fn values_per_key(self) -> usize {
        if self == Interpolation::CubicSpline { 3 } else { 1 }
    }
}

/// Vérifié à la lecture du fichier : au moins une clé, des instants qui ne reculent jamais, et [`Interpolation::values_per_key`] valeurs pour chacun.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Keys<T> {
    /// En secondes.
    pub times: Vec<f32>,
    pub values: Vec<T>,
    pub interpolation: Interpolation,
}

impl<T: Copy + Add<Output = T> + Mul<f32, Output = T>> Keys<T> {
    /// La valeur à cet instant. Avant la première clé, c'est la première ; après la dernière, la dernière. `mix` va d'une valeur, à 0, vers une autre, à 1.
    fn sample(&self, time: f32, mix: impl Fn(T, T, f32) -> T) -> T {
        let value = |key: usize| match self.interpolation {
            Interpolation::CubicSpline => self.values[key * 3 + 1],
            Interpolation::Step | Interpolation::Linear => self.values[key],
        };
        // Les clés sont dans l'ordre : `partition_point` trouve par dichotomie la première qui vient après `time`.
        let next = self.times.partition_point(|key| *key <= time);
        if next == 0 {
            return value(0);
        }
        let previous = next - 1;
        if next == self.times.len() {
            return value(previous);
        }

        // Jamais nul : `next` est après `time`, et `previous` avant ou au même instant.
        let gap = self.times[next] - self.times[previous];
        let t = (time - self.times[previous]) / gap;
        match self.interpolation {
            Interpolation::Step => value(previous),
            Interpolation::Linear => mix(value(previous), value(next), t),
            Interpolation::CubicSpline => {
                // La courbe de Hermite : elle passe par les deux clés, avec la pente demandée à chacune. Les pentes sont par seconde.
                let (start_slope, end_slope) = (self.values[previous * 3 + 2] * gap, self.values[next * 3] * gap);
                let (t2, t3) = (t * t, t * t * t);
                value(previous) * (2.0 * t3 - 3.0 * t2 + 1.0) + start_slope * (t3 - 2.0 * t2 + t) + value(next) * (3.0 * t2 - 2.0 * t3) + end_slope * (t3 - t2)
            }
        }
    }
}

impl Track {
    fn end(&self) -> f32 {
        let times = match &self.values {
            TrackValues::Translation(keys) | TrackValues::Scale(keys) => &keys.times,
            TrackValues::Rotation(keys) => &keys.times,
        };
        times.last().copied().unwrap_or(0.0)
    }

    fn apply(&self, time: f32, transform: &mut Transform) {
        match &self.values {
            TrackValues::Translation(keys) => transform.translation = keys.sample(time, Vec3::lerp),
            TrackValues::Scale(keys) => transform.scale = keys.sample(time, Vec3::lerp),
            TrackValues::Rotation(keys) => {
                // `slerp` tourne à vitesse constante, par le chemin le plus court. La courbe, elle, ne donne pas une longueur de 1.
                let rotation = keys.sample(time, Quat::slerp);
                transform.rotation = if rotation.length_squared() > 0.0 { rotation.normalize() } else { Quat::IDENTITY };
            }
        }
    }

    /// Remet la propriété animée comme dans le fichier.
    fn reset(&self, rest: &Transform, transform: &mut Transform) {
        match &self.values {
            TrackValues::Translation(_) => transform.translation = rest.translation,
            TrackValues::Rotation(_) => transform.rotation = rest.rotation,
            TrackValues::Scale(_) => transform.scale = rest.scale,
        }
    }
}

impl Animation {
    pub(super) fn new(name: String, tracks: Vec<Track>) -> Self {
        let duration = tracks.iter().map(Track::end).fold(0.0, f32::max);
        Self { name, duration, tracks }
    }

    /// Son nom dans le fichier. Sans nom, c'est « animation 0 » pour la première, « animation 1 » pour la deuxième.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// En secondes, à vitesse normale : l'instant de la dernière clé.
    pub fn duration(&self) -> f32 {
        self.duration
    }
}

/// Joue les animations d'un modèle. À mettre sur la racine donnée par [`Model::spawn`], même si le fichier n'est pas encore lu : l'animation commencera
/// à son arrivée.
///
/// ```no_run
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::scene::{AnimationPlayer, Model, Scene};
///
/// # fn play(scene: &mut Scene, assets: &Assets) {
/// let robot = Model::declare_file("robot.glb", assets);
/// let root = robot.spawn(scene.world_mut());
/// scene.world_mut().entity_mut(root).insert(AnimationPlayer::new("Walk"));
///
/// // Plus tard, dans un système ou ailleurs.
/// if let Some(mut player) = scene.world_mut().get_mut::<AnimationPlayer>(root) {
///     player.play("Run");
///     player.speed = 1.5;
/// }
/// # }
/// ```
///
/// Chaque exemplaire du modèle a le sien : ils partagent les clés, mais pas l'instant.
///
/// [`Scene::update`](crate::scene::Scene::update) fait avancer l'animation, qui écrit dans le [`Transform`] des nœuds, puis lance les systèmes du jeu. Le jeu
/// a donc le dernier mot : un mech peut marcher pendant qu'un système tourne son torse vers sa cible. Il doit le refaire à chaque pas, car
/// l'animation remplace le résultat au pas suivant. Les nœuds qu'aucune piste n'anime restent au jeu.
#[derive(Component, Debug, Clone)]
pub struct AnimationPlayer {
    name: String,
    time: f32,
    looping: bool,
    finished: bool,

    /// 1 par défaut, 2 pour aller deux fois plus vite. En dessous de 0, l'animation recule : pour la jouer une seule fois à l'envers, commencer par
    /// [`seek`](Self::seek) vers sa fin.
    pub speed: f32,
    /// Fige le modèle dans sa pose.
    pub paused: bool,

    /// L'animation `name`, cherchée une seule fois.
    found: Found,
    /// Celle dont la pose est dans les entités.
    posed: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    NotYet,
    At(usize),
    Unknown,
}

impl AnimationPlayer {
    /// Joue cette animation en boucle.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            time: 0.0,
            looping: true,
            finished: false,
            speed: 1.0,
            paused: false,
            found: Found::NotYet,
            posed: None,
        }
    }

    /// Passe à cette animation, en boucle et depuis le début. Sans effet si elle est déjà jouée en boucle : le jeu peut l'appeler à chaque pas.
    ///
    /// Un nom que le modèle n'a pas donne un avertissement, avec la liste des siens. Le modèle reprend alors sa pose de départ.
    pub fn play(&mut self, name: &str) {
        if self.name != name || !self.looping {
            self.start(name, true);
        }
    }

    /// Joue cette animation une seule fois, toujours depuis le début, puis garde la dernière pose : voir [`is_finished`](Self::is_finished).
    pub fn play_once(&mut self, name: &str) {
        self.start(name, false);
    }

    fn start(&mut self, name: &str, looping: bool) {
        if self.name != name {
            self.name = name.to_string();
            self.found = Found::NotYet;
        }
        (self.time, self.looping, self.finished) = (0.0, looping, false);
    }

    /// Le nom de l'animation demandée.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Où en est l'animation, en secondes depuis son début.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Va à cet instant. Au-delà de la fin, une boucle recommence. Donner un instant différent à chaque exemplaire évite qu'ils marchent tous au pas.
    pub fn seek(&mut self, time: f32) {
        if time.is_finite() {
            self.time = time;
        }
    }

    /// Une animation lancée par [`play_once`](Self::play_once) est arrivée au bout. `false` tant que le modèle n'est pas lu, et `true` s'il n'a pas cette
    /// animation : un jeu qui attend la fin d'un geste n'est jamais bloqué.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Cherche l'animation par son nom. Un seul avertissement si elle n'existe pas.
    fn find(&mut self, animations: &[Animation]) -> Option<usize> {
        if self.found == Found::NotYet {
            self.found = match animations.iter().position(|animation| animation.name == self.name) {
                Some(index) => Found::At(index),
                None => {
                    let known: Vec<_> = animations.iter().map(Animation::name).collect();
                    let known = if known.is_empty() { "il n'en a aucune".to_string() } else { format!("il a : {}", known.join(", ")) };
                    warn!("[Animation] « {} » n'existe pas dans ce modèle, {known}", self.name);
                    Found::Unknown
                }
            };
        }
        match self.found {
            Found::At(index) => Some(index),
            Found::NotYet | Found::Unknown => None,
        }
    }

    /// `step` en secondes.
    fn advance(&mut self, step: f32, duration: f32) {
        if !self.paused {
            self.seek(self.time + step * self.speed);
        }
        if self.looping {
            // Une animation d'une seule clé est une pose : elle ne dure rien.
            self.time = if duration > 0.0 { self.time.rem_euclid(duration) } else { 0.0 };
        } else {
            self.time = self.time.clamp(0.0, duration);
            self.finished = if self.speed < 0.0 { self.time <= 0.0 } else { self.time >= duration };
        }
    }
}

/// Sur la racine d'un modèle lu.
#[derive(Component, Debug)]
pub(super) struct AnimatedModel {
    pub model: Model,
    /// L'entité de chaque nœud, dans l'ordre du modèle.
    pub nodes: Vec<Entity>,
}

type Players = Query<'static, 'static, (Entity, &'static mut AnimationPlayer, Option<&'static AnimatedModel>, Has<AwaitedModel>)>;

/// De quoi trouver les lecteurs et les entités qu'ils animent. Gardé d'un pas à l'autre.
pub(super) type AnimationState = SystemState<(Players, Query<'static, 'static, &'static mut Transform>)>;

/// Fait avancer chaque lecteur, puis place les nœuds de son modèle.
///
/// Sans `step`, ne s'occupe que des modèles qui n'ont pas encore été animés, sans les faire avancer. Sinon, un modèle posé entre deux pas de simulation se
/// montrerait un instant dans sa pose de départ, souvent les bras en croix.
pub(super) fn play_animations(world: &mut World, state: &mut AnimationState, step: Option<Duration>) {
    let (mut players, mut transforms) = state.get_mut(world).expect("une requête accepte tous les mondes");
    for (root, mut player, model, is_awaited) in &mut players {
        if step.is_none() && player.found != Found::NotYet {
            continue;
        }
        let Some(AnimatedModel { model, nodes }) = model else {
            if !is_awaited && player.found == Found::NotYet {
                warn!("[Animation] « {} » ne peut pas être jouée : {root} n'est pas la racine d'un modèle", player.name);
                (player.found, player.finished) = (Found::Unknown, !player.looping);
            }
            continue;
        };

        let animations = model.animations();
        let index = player.find(animations);
        if step.is_none() && player.posed.is_some() {
            continue;
        }
        if player.posed != index {
            // Ce que la nouvelle animation n'anime pas doit revenir comme dans le fichier : un bras levé ne reste pas en l'air.
            for track in player.posed.iter().flat_map(|posed| &animations[*posed].tracks) {
                if let Ok(mut transform) = transforms.get_mut(nodes[track.node]) {
                    track.reset(model.rest_transform(track.node), &mut transform);
                }
            }
            player.posed = index;
        }
        let Some(index) = index else {
            player.finished = !player.looping;
            continue;
        };
        player.advance(step.unwrap_or_default().as_secs_f32(), animations[index].duration);
        for track in &animations[index].tracks {
            // Le jeu a pu détruire un nœud.
            if let Ok(mut transform) = transforms.get_mut(nodes[track.node]) {
                track.apply(player.time, &mut transform);
            }
        }
    }
}
