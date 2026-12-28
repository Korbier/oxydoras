use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Priority, Texture};
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Hidden, Light, LoadingGroup, Model, Scene, SceneView, SimulationStep, Transform};

use crate::images;
use crate::loading_screen::LoadingScreen;
use crate::panels::{LevelReport, RoomReport};

const ROBOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1022_models/robot.gltf");

/// Les pièces se suivent vers -Z. La première commence à `z = 0`. Le jardin, le dernier, n'a pas de murs.
const NAMES: [&str; 4] = ["Hall", "Galerie", "Atelier", "Jardin"];
const GARDEN: usize = NAMES.len() - 1;
const ROOM_DEPTH: f32 = 12.0;
const ROOM_WIDTH: f32 = 10.0;
const ROOM_HEIGHT: f32 = 4.0;
const DOOR_WIDTH: f32 = 2.4;
const DOOR_HEIGHT: f32 = 3.0;

/// À cette distance d'une porte, on veut entrer.
const DOOR_REACH: f32 = 4.5;
/// À quelle vitesse une porte monte dans le mur, en mètres par seconde.
const DOOR_SPEED: f32 = 2.5;

/// Le côté des images, en pixels.
const LARGE_IMAGE: u32 = 1024;
const STONE_IMAGE: u32 = 512;

const EYES: f32 = 1.7;
const COLOSSUS_PLACE: Vec3 = Vec3::new(18.0, 0.0, -175.0);

/// Une porte qui s'ouvre toute seule. `is_open` change dans [`Level::open`].
#[derive(Component)]
struct Door {
    is_open: bool,
}

fn move_doors(step: Res<SimulationStep>, mut doors: Query<(&Door, &mut Transform)>) {
    for (door, mut transform) in &mut doors {
        let target = if door.is_open { DOOR_HEIGHT * 1.5 } else { DOOR_HEIGHT / 2.0 };
        transform.translation.y = (transform.translation.y + DOOR_SPEED * step.0.as_secs_f32()).min(target);
    }
}

struct Room {
    /// Porte tous les objets de la pièce, et reste [`Hidden`] tant que la porte est fermée : le dessin ne demande alors rien.
    entity: Entity,
    /// La porte par laquelle on entre. La première pièce n'en a pas.
    door: Option<Entity>,
    is_open: bool,
    /// Ce que le jeu a demandé pour elle.
    group: Option<LoadingGroup>,
}

pub struct Level {
    scene: Scene,
    rooms: Vec<Room>,
    /// Le sol du jardin, à part de ses menhirs.
    garden_ground: Entity,
    colossus: Model,
    resources: Resources,
    reports: ValueSender<LevelReport>,
    cameras: Cameras,
    controller: FreeCameraController,
}

/// Déclare les ressources, et les retient pour les enlever à la fin du niveau.
struct Resources {
    assets: Assets,
    meshes: Vec<Handle<Mesh>>,
    textures: Vec<Handle<Texture>>,
    materials: Vec<Handle<Material>>,
    models: Vec<Model>,
}

impl Resources {
    /// Un matériau dont l'image sera calculée plus tard, par le thread de chargement.
    fn painted(&mut self, image: impl Fn() -> Texture + Send + Sync + 'static) -> Handle<Material> {
        let texture = self.assets.textures.declare(move || Ok(image()));
        let material = self.assets.materials.add(Material { roughness: 0.85, ..Material::textured(texture) });
        self.textures.push(texture);
        self.materials.push(material);
        material
    }

    fn model(&mut self, path: &str) -> Model {
        let model = Model::declare_file(path, &self.assets);
        self.models.push(model.clone());
        model
    }
}

/// Quand le niveau s'en va, avec R ou en quittant, il rend la mémoire du GPU. Annule aussi ce qui n'est pas encore arrivé.
impl Drop for Resources {
    fn drop(&mut self) {
        self.meshes.iter().for_each(|mesh| self.assets.meshes.remove(*mesh));
        self.materials.iter().for_each(|material| self.assets.materials.remove(*material));
        self.textures.iter().for_each(|texture| self.assets.textures.remove(*texture));
        self.models.drain(..).for_each(Model::remove);
    }
}

/// La hauteur du sol du jardin, à plat devant la porte.
fn garden_height(x: f32, z: f32) -> f32 {
    let distance = Vec3::new(x, 0.0, z - garden_door()).length();
    ((x * 0.07).sin() * (z * 0.06).cos() * 2.5 + (x * 0.17 + z * 0.13).sin() * 0.6) * ((distance - 10.0) / 40.0).clamp(0.0, 1.0)
}

/// La place, en Z, de la porte qui mène à une pièce.
fn door_place(room: usize) -> f32 {
    -(room as f32) * ROOM_DEPTH
}

fn garden_door() -> f32 {
    door_place(GARDEN)
}

impl Level {
    /// Pose tout le niveau. Rien n'est lu ni calculé : c'est immédiat.
    pub fn new(assets: Assets, reports: ValueSender<LevelReport>) -> Self {
        let mut scene = Scene::new();
        scene.add_systems(move_doors);
        let mut resources = Resources { assets, meshes: Vec::new(), textures: Vec::new(), materials: Vec::new(), models: Vec::new() };

        let robot = resources.model(ROBOT);
        let colors = [Vec3::new(0.62, 0.3, 0.22), Vec3::new(0.3, 0.38, 0.55), Vec3::new(0.42, 0.5, 0.32)];
        let mut rooms: Vec<_> = (0..GARDEN).map(|number| build_room(&mut scene, &mut resources, number, colors[number])).collect();
        furnish_hall(&mut scene, &mut resources, rooms[0].entity, &robot);
        furnish_gallery(&mut scene, &mut resources, rooms[1].entity);
        furnish_workshop(&mut scene, &mut resources, rooms[2].entity, &robot);
        // Le même fichier, mais un autre modèle : il a ses propres ressources, et le jeu peut le demander seul.
        let colossus = resources.model(ROBOT);
        let (garden, garden_ground) = build_garden(&mut scene, &mut resources, &colossus);
        rooms.push(garden);

        let mut camera = Camera::new(Vec3::new(0.0, EYES, -1.5));
        camera.look_at(Vec3::new(0.0, EYES, -20.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, rooms, garden_ground, colossus, resources, reports, cameras, controller }
    }

    /// Pour l'écran de chargement, qui attend ce groupe. Le reste du niveau n'est pas demandé.
    pub fn request_first_room(&mut self) -> LoadingGroup {
        let group = self.request(0, Priority::Urgent);
        self.open(0);
        group
    }

    /// Demande tout ce que contient une pièce. Demander de nouveau peut augmenter la priorité.
    fn request(&mut self, room: usize, priority: Priority) -> LoadingGroup {
        let group = self.scene.request(self.rooms[room].entity, &self.resources.assets, priority);
        self.rooms[room].group = Some(group.clone());
        group
    }

    /// Le moteur mesure les distances jusqu'à l'origine d'un objet. Celle du sol est au milieu du jardin, à 90 mètres : il arriverait après des
    /// menhirs. Le jeu sait mieux, donc il impose la priorité.
    fn request_garden_ground(&mut self, priority: Priority) -> LoadingGroup {
        self.scene.request(self.garden_ground, &self.resources.assets, priority)
    }

    fn open(&mut self, room: usize) {
        let Room { entity, door, is_open, .. } = &mut self.rooms[room];
        *is_open = true;
        let world = self.scene.world_mut();
        world.entity_mut(*entity).remove::<Hidden>();
        if let Some(mut door) = door.and_then(|door| world.get_mut::<Door>(door)) {
            door.is_open = true;
        }
    }

    /// Prépare la pièce suivante, et ouvre la porte quand elle est prête.
    fn follow_player(&mut self) {
        let place = self.cameras.main().position.z;
        let current = ((-place / ROOM_DEPTH).max(0.0) as usize).min(GARDEN);
        let next = current + 1;
        if next >= GARDEN {
            // Le jardin est trop grand pour le préparer en entier : sa porte n'attend que le sol, et le dessin demande le reste.
            let is_near = place - garden_door() < DOOR_REACH;
            if !self.rooms[GARDEN].is_open && self.request_garden_ground(if is_near { Priority::Urgent } else { Priority::Background }).progress().is_complete() && is_near {
                self.open(GARDEN);
            }
            return;
        }
        if self.rooms[next].is_open {
            return;
        }
        if self.rooms[next].group.is_none() {
            // Le joueur vient d'entrer : il a le temps de regarder autour de lui.
            self.request(next, Priority::Background);
        }
        if place - door_place(next) < DOOR_REACH && self.request(next, Priority::Urgent).progress().is_complete() {
            self.open(next);
        }
    }

    /// Va directement dans une pièce, sans attendre qu'elle soit prête : ses objets apparaissent un par un.
    fn jump_to(&mut self, room: usize) {
        for opened in 0..=room {
            if !self.rooms[opened].is_open {
                self.open(opened);
            }
        }
        if room < GARDEN {
            self.request(room, Priority::Urgent);
        } else {
            self.request_garden_ground(Priority::Urgent);
        }
        let camera = self.cameras.main_mut();
        camera.position = Vec3::new(0.0, EYES, door_place(room) - 1.5);
        camera.look_at(Vec3::new(0.0, EYES, door_place(room) - 20.0));
    }

    pub fn send_report(&self) {
        let rooms = self.rooms.iter().zip(NAMES).map(|(room, name)| RoomReport { name, is_open: room.is_open, progress: room.group.as_ref().map(LoadingGroup::progress) });
        self.reports.send(LevelReport { rooms: rooms.collect(), loading: self.resources.assets.loading_report() });
    }
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyR) {
            commands.pop();
            commands.push(Box::new(LoadingScreen::new(self.resources.assets.clone(), self.reports.clone())));
        }
        for (room, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].into_iter().enumerate() {
            if frame.input.is_key_pressed(key) {
                self.jump_to(room);
            }
        }
        if frame.input.is_key_pressed(KeyCode::KeyC) {
            // Au fond du jardin, il passerait après presque tous les menhirs.
            self.colossus.request_with(Priority::Urgent);
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        self.follow_player();
        self.send_report();
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.ambient_light = Vec3::splat(0.25);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

/// Un objet de la pièce, à une place donnée dans le monde.
fn place(scene: &mut Scene, room: Entity, mesh: Handle<Mesh>, material: Handle<Material>, transform: Transform) -> Entity {
    scene.world_mut().spawn((Appearance::new(mesh, material), transform, ChildOf(room))).id()
}

fn place_robot(scene: &mut Scene, room: Entity, robot: &Model, position: Vec3, size: f32, turn: f32) {
    let root = robot.spawn(scene.world_mut());
    let transform = Transform::from_translation(position).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size));
    scene.world_mut().entity_mut(root).insert((transform, ChildOf(room)));
}

/// Le sol, les murs, la lumière, et la porte d'entrée. Les murs ont leur propre image, que rien d'autre ne partage.
fn build_room(scene: &mut Scene, resources: &mut Resources, number: usize, color: Vec3) -> Room {
    let cube = resources.assets.meshes.shape(Shape::Cube);
    let entity = scene.world_mut().spawn((Transform::default(), Hidden)).id();
    let walls = resources.painted(move || images::bricks(LARGE_IMAGE, color));
    let floor = resources.painted(move || images::tiles(LARGE_IMAGE, Vec3::splat(0.75), color * 0.8));
    // Une simple couleur n'a rien à charger.
    let plaster = resources.assets.materials.color(color.lerp(Vec3::ONE, 0.6));

    let front = door_place(number);
    let middle = front - ROOM_DEPTH / 2.0;
    let mut block = |material, center: Vec3, size: Vec3| place(scene, entity, cube, material, Transform::from_translation(center).with_scale(size));
    block(floor, Vec3::new(0.0, -0.1, middle), Vec3::new(ROOM_WIDTH, 0.2, ROOM_DEPTH));
    block(plaster, Vec3::new(0.0, ROOM_HEIGHT + 0.1, middle), Vec3::new(ROOM_WIDTH, 0.2, ROOM_DEPTH));
    for side in [-1.0, 1.0] {
        block(walls, Vec3::new(side * (ROOM_WIDTH / 2.0 + 0.1), ROOM_HEIGHT / 2.0, middle), Vec3::new(0.2, ROOM_HEIGHT, ROOM_DEPTH));
    }
    // Le mur du fond appartient à cette pièce, avec le trou de la porte suivante.
    let back = front - ROOM_DEPTH;
    let beside = (ROOM_WIDTH - DOOR_WIDTH) / 2.0;
    for side in [-1.0, 1.0] {
        block(plaster, Vec3::new(side * (DOOR_WIDTH + beside) / 2.0, ROOM_HEIGHT / 2.0, back), Vec3::new(beside, ROOM_HEIGHT, 0.2));
    }
    block(plaster, Vec3::new(0.0, (DOOR_HEIGHT + ROOM_HEIGHT) / 2.0, back), Vec3::new(DOOR_WIDTH, ROOM_HEIGHT - DOOR_HEIGHT, 0.2));
    if number == 0 {
        block(plaster, Vec3::new(0.0, ROOM_HEIGHT / 2.0, front), Vec3::new(ROOM_WIDTH, ROOM_HEIGHT, 0.2));
    }
    scene.world_mut().spawn((Light::point(Vec3::new(1.0, 0.93, 0.8), 14.0, 14.0), Transform::from_translation(Vec3::new(0.0, 3.4, middle)), ChildOf(entity)));

    let door = (number > 0).then(|| build_door(scene, resources, number));
    Room { entity, door, is_open: false, group: None }
}

/// La porte n'est l'enfant d'aucune pièce : elle se voit avant que celle qu'elle ferme soit prête.
fn build_door(scene: &mut Scene, resources: &Resources, room: usize) -> Entity {
    let steel = resources.assets.materials.shared(Material { base_color: Vec3::new(0.75, 0.45, 0.12), roughness: 0.5, ..Default::default() });
    let transform = Transform::from_translation(Vec3::new(0.0, DOOR_HEIGHT / 2.0, door_place(room))).with_scale(Vec3::new(DOOR_WIDTH, DOOR_HEIGHT, 0.12));
    scene.world_mut().spawn((Appearance::new(resources.assets.meshes.shape(Shape::Cube), steel), transform, Door { is_open: false })).id()
}

fn furnish_hall(scene: &mut Scene, resources: &mut Resources, room: Entity, robot: &Model) {
    let wood = resources.painted(|| images::planks(LARGE_IMAGE));
    let cube = resources.assets.meshes.shape(Shape::Cube);
    for (x, y, z, size) in [(-3.6, 0.5, -9.8, 1.0), (-2.5, 0.4, -10.4, 0.8), (-3.5, 1.35, -9.9, 0.7)] {
        place(scene, room, cube, wood, Transform::from_translation(Vec3::new(x, y, z)).with_scale(Vec3::splat(size)));
    }
    place_robot(scene, room, robot, Vec3::new(3.0, 0.0, -9.0), 1.0, -0.4);
}

/// Douze tableaux, chacun avec son image : la pièce la plus longue à charger.
fn furnish_gallery(scene: &mut Scene, resources: &mut Resources, room: Entity) {
    let square = resources.assets.meshes.shape(Shape::Square);
    for number in 0..12 {
        let image = resources.painted(move || images::painting(LARGE_IMAGE, number));
        let side = if number % 2 == 0 { -1.0 } else { 1.0 };
        let position = Vec3::new(side * (ROOM_WIDTH / 2.0 - 0.05), 1.8, door_place(1) - 1.4 - (number / 2) as f32 * 1.85);
        // Tourné vers le milieu de la pièce.
        place(scene, room, square, image, Transform::from_translation(position).with_rotation(Quat::from_rotation_y(-side * FRAC_PI_2)).with_scale(Vec3::splat(1.5)));
    }
}

fn furnish_workshop(scene: &mut Scene, resources: &mut Resources, room: Entity, robot: &Model) {
    let front = door_place(2);
    let wood = resources.painted(|| images::planks(LARGE_IMAGE));
    let cube = resources.assets.meshes.shape(Shape::Cube);
    for row in 0..3 {
        let z = front - 3.0 - row as f32 * 3.0;
        // Déjà lu pour le hall : ces exemplaires n'attendent rien.
        place_robot(scene, room, robot, Vec3::new(-3.4, 0.0, z), 1.0, FRAC_PI_2);
        place(scene, room, cube, wood, Transform::from_translation(Vec3::new(3.6, 0.5, z)));
    }
    // Un mesh déclaré, aux tangentes calculées dans le thread de chargement.
    let ball = resources.assets.meshes.declare(|| Ok(Mesh::sphere(128)));
    resources.meshes.push(ball);
    let marble = resources.painted(|| images::stone(LARGE_IMAGE, 3));
    place(scene, room, ball, marble, Transform::from_translation(Vec3::new(3.6, 1.45, front - 6.0)).with_scale(Vec3::splat(0.9)));
}

/// Un grand espace ouvert : 120 menhirs, chacun avec son image, et un colosse tout au fond. Renvoie aussi son sol, le seul que le
/// jeu demande.
fn build_garden(scene: &mut Scene, resources: &mut Resources, colossus: &Model) -> (Room, Entity) {
    let entity = scene.world_mut().spawn((Transform::default(), Hidden)).id();
    let sun = Transform::default().with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4));
    scene.world_mut().spawn((Light::directional(Vec3::new(1.0, 0.95, 0.85), 2.0), sun, ChildOf(entity)));

    let center = garden_door() - 90.0;
    let hills = resources.assets.meshes.declare(move || Ok(Mesh::terrain(180.0, 180, |x, z| garden_height(x, center + z))));
    resources.meshes.push(hills);
    let grass = resources.painted(|| images::grass(LARGE_IMAGE));
    let ground = place(scene, entity, hills, grass, Transform::from_translation(Vec3::new(0.0, -0.02, center)));

    let block = resources.assets.meshes.shape(Shape::Cube);
    for number in 0..120 {
        let (column, row) = (number % 10, number / 10);
        // Une allée au milieu, et un peu de désordre.
        let side = column as f32 - 4.5;
        let x = side * 9.0 + side.signum() * 2.0 + (number as f32 * 2.4).sin() * 2.0;
        let z = garden_door() - 9.0 - row as f32 * 11.0 + (number as f32 * 1.7).cos() * 2.5;
        let height = 2.5 + (number as f32 * 3.1).sin().abs() * 2.5;
        let image = resources.painted(move || images::stone(STONE_IMAGE, number));
        let transform = Transform::from_translation(Vec3::new(x, garden_height(x, z) + height / 2.0 - 0.3, z)).with_rotation(Quat::from_rotation_y(number as f32)).with_scale(Vec3::new(1.3, height, 0.9));
        place(scene, entity, block, image, transform);
    }
    let Vec3 { x, z, .. } = COLOSSUS_PLACE;
    place_robot(scene, entity, colossus, Vec3::new(x, garden_height(x, z), z), 14.0, 0.0);

    (Room { entity, door: Some(build_door(scene, resources, GARDEN)), is_open: false, group: None }, ground)
}
