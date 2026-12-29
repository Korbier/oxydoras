//! Exemple : regarder et modifier la scène pendant que le jeu tourne.
//!
//! La scène décrit ses entités dans la vue, l'inspecteur les montre, et ses changements reviennent à la scène.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use bevy_ecs::prelude::{ChildOf, Name};
use image_copy::ImageCopy;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::FrameContext;
use oxydoras_core::glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use oxydoras_core::rendering::debug::SceneInspector;
use oxydoras_core::input::{ElementState, Input, MouseButton};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::{Appearance, EntityView, Hidden, Light, LightKind, Scene, SceneEdit, SceneView, Transform};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use picture::{FORMAT, Picture, draw_views};
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, WindowEvent};

const STEP: Duration = Duration::from_millis(16);

fn entities(scene: &mut Scene) -> Vec<EntityView> {
    let mut view = SceneView::default();
    scene.list_entities(&mut view);
    view.entities.unwrap()
}

/// Un nom par ligne, décalé selon la profondeur.
fn outline(scene: &mut Scene) -> Vec<String> {
    entities(scene).iter().map(|view| format!("{}{}", "-".repeat(view.depth), view.name.as_deref().unwrap_or("?"))).collect()
}

#[test]
fn lists_the_hierarchy() {
    let (assets, _updates) = Assets::new();
    let cube = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::ONE));
    let mut scene = Scene::new();
    let world = scene.world_mut();
    let place = Transform::from_translation(Vec3::X);
    let mech = world.spawn((Name::new("mech"), place)).id();
    let ground = world.spawn((Name::new("sol"), cube)).id();
    let turret = world.spawn((Name::new("tourelle"), cube, ChildOf(mech))).id();
    world.spawn((cube, ChildOf(turret)));
    world.spawn((Name::new("jambe"), cube, Hidden, ChildOf(mech)));

    let expected = ["mech", "-tourelle", "--?", "-jambe", "sol"];
    assert_eq!(outline(&mut scene), expected);
    let list = entities(&mut scene);
    assert_eq!(
        list[0],
        EntityView {
            entity: mech,
            depth: 0,
            name: Some("mech".into()),
            transform: Some(place),
            appearance: None,
            light: None,
            animation: None,
            hidden: false
        }
    );
    assert_eq!((list[3].appearance, list[3].hidden), (Some(cube), true));

    // Les lignes ne bougent pas quand une entité gagne un composant.
    scene.apply(SceneEdit::SetHidden(mech, true));
    assert_eq!(outline(&mut scene), expected);
    scene.apply(SceneEdit::SetHidden(ground, true));
    assert_eq!(outline(&mut scene), expected);
}

#[test]
fn applies_the_edits() {
    let (assets, _updates) = Assets::new();
    let [red, blue] = [Vec3::X, Vec3::Z].map(|color| assets.materials.color(color));
    let mut scene = Scene::new();
    let cube = scene.world_mut().spawn(Appearance::new(assets.meshes.shape(Shape::Cube), red)).id();
    let group = scene.world_mut().spawn(Name::new("groupe")).id();
    let bulb = scene.world_mut().spawn(Light::point(Vec3::ONE, 1.0, 5.0)).id();
    scene.update(STEP);

    let rotation = Quat::from_rotation_y(1.0);
    scene.apply(SceneEdit::SetTranslation(cube, Vec3::X));
    scene.apply(SceneEdit::SetRotation(cube, rotation));
    scene.apply(SceneEdit::SetScale(cube, Vec3::splat(2.0)));
    scene.apply(SceneEdit::SetMaterial(cube, blue));
    let brighter = Light::point(Vec3::X, 3.0, 8.0);
    scene.apply(SceneEdit::SetLight(bulb, brighter));
    // Rien de tout cela ne peut se faire : la scène ne change pas.
    scene.apply(SceneEdit::SetTranslation(cube, Vec3::splat(f32::INFINITY)));
    scene.apply(SceneEdit::SetScale(group, Vec3::ZERO));
    scene.apply(SceneEdit::SetMaterial(group, red));
    scene.apply(SceneEdit::SetLight(bulb, Light::point(Vec3::X, f32::NAN, 8.0)));
    scene.apply(SceneEdit::SetLight(group, brighter));

    let expected = Transform { translation: Vec3::X, rotation, scale: Vec3::splat(2.0) };
    assert_eq!(scene.world().get::<Transform>(cube), Some(&expected));
    assert!(scene.world().get::<Transform>(group).is_none());
    assert_eq!((scene.world().get::<Light>(bulb), scene.world().get::<Light>(group)), (Some(&brighter), None));

    // Affiché tout de suite à sa nouvelle place, sans attendre un pas de simulation.
    let objects = |scene: &mut Scene| {
        let mut view = SceneView::default();
        scene.build_view(0.0, &mut view);
        view.objects
    };
    let [object] = objects(&mut scene)[..] else { panic!() };
    assert_eq!((object.world_from_object, object.material), (expected.matrix(), blue));

    scene.apply(SceneEdit::SetHidden(cube, true));
    assert!(objects(&mut scene).is_empty());
    scene.apply(SceneEdit::SetHidden(cube, false));
    assert_eq!(objects(&mut scene).len(), 1);

    // L'entité peut disparaître entre l'image où le joueur la voit et la suivante.
    scene.world_mut().despawn(cube);
    for edit in [SceneEdit::SetTranslation(cube, Vec3::ZERO), SceneEdit::SetMaterial(cube, red), SceneEdit::SetHidden(cube, true)] {
        scene.apply(edit);
    }
}

const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");
const SIZE: (u32, u32) = (400, 560);

struct InspectorRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl InspectorRenderer {
    fn new(context: &RenderContext, picture: Picture, edits: Sender<SceneEdit>) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let result = graph.create_image("résultat", FORMAT);
        let mut inspector = SceneInspector::default();
        let panels = move |ui: &_, view: &_| {
            if let Some(edit) = inspector.show(ui, view) {
                edits.send(edit).unwrap();
            }
        };
        graph.add_pass(GuiPass::new(context, result, panels)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for InspectorRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

/// Un joueur qui clique et fait glisser, avec le même aller-retour que dans un jeu.
#[test]
fn edits_with_the_mouse() -> Result<(), CoreError> {
    let (assets, _updates) = Assets::new();
    let mesh = assets.meshes.shape(Shape::Cube);
    let [red, blue] = [Vec3::X, Vec3::Z].map(|color| assets.materials.color(color));
    let mut scene = Scene::new();
    let headlight = Light::spot(Vec3::ONE, 2.0, 10.0, 0.5);
    let mech = scene.world_mut().spawn((Name::new("mech"), Appearance::new(mesh, red), headlight)).id();
    let turret = scene.world_mut().spawn((Name::new("tourelle"), Appearance::new(mesh, blue), ChildOf(mech))).id();

    let (sender, edits) = channel();
    let create = |context: &RenderContext, _, picture| InspectorRenderer::new(context, picture, sender);
    let drawn = draw_views(DeviceDescription::default(), SIZE, create, |_, draw| {
        let mut input = Input::default();
        let mut index = 0;
        let mut play = |event: &dyn Fn(&mut Input)| -> Result<(), CoreError> {
            event(&mut input);
            for _ in 0..2 {
                edits.try_iter().for_each(|edit| scene.apply(edit));
                let frame = FrameContext { index, elapsed: STEP, input: input.take_view(), ..Default::default() };
                let mut view = SceneView { frame, ..Default::default() };
                scene.build_view(1.0, &mut view);
                scene.list_entities(&mut view);
                draw(&view)?;
                index += 1;
            }
            Ok(())
        };
        let mut drag = |from: (f64, f64), to: (f64, f64)| -> Result<(), CoreError> {
            play(&|input| move_cursor(input, from))?;
            play(&|input| input.mouse_button_event(MouseButton::Left, ElementState::Pressed))?;
            // En plusieurs fois, comme une vraie souris.
            for step in 1..=4 {
                let part = f64::from(step) / 4.0;
                play(&|input| move_cursor(input, (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part)))?;
            }
            play(&|input| input.mouse_button_event(MouseButton::Left, ElementState::Released))
        };

        let tree_line = (100.0, 96.0);
        drag(tree_line, tree_line)?; // la tourelle
        drag((65.0, 417.0), (115.0, 417.0))?; // sa position en X
        drag((145.0, 440.0), (385.0, 440.0))?; // sa rotation autour de Y
        drag((150.0, 486.0), (150.0, 486.0))?; // la liste des matériaux
        drag((100.0, 510.0), (100.0, 510.0))?; // le premier
        drag((38.0, 394.0), (38.0, 394.0))?; // cachée

        // Le mech porte une lumière : ses réglages sont sous les autres.
        drag((100.0, 79.0), (100.0, 79.0))?;
        drag((60.0, 446.0), (160.0, 446.0))?; // son intensité
        drag((60.0, 469.0), (20.0, 469.0))?; // sa portée
        drag((200.0, 492.0), (225.0, 492.0)) // le bord du cône
    })?;
    if drawn.is_none() {
        return Ok(());
    }

    let list = entities(&mut scene);
    let [mech_view, turret_view] = &list[..] else { panic!("{list:?}") };
    assert_eq!((mech_view.transform, mech_view.hidden), (Some(Transform::default()), false), "seule la tourelle a bougé");
    let light = mech_view.light.unwrap();
    let LightKind::Spot { range, inner_angle, outer_angle } = light.kind else { panic!("{light:?}") };
    assert!(light.color == Vec3::ONE && light.intensity > 5.0 && range > 5.0 && range < 9.5, "{light:?}");
    assert!((inner_angle - 0.4).abs() < 1e-4 && outer_angle > 0.53, "{light:?}");
    assert_eq!((turret_view.entity, turret_view.hidden), (turret, true));
    assert_eq!(turret_view.appearance, Some(Appearance::new(mesh, red)));
    let transform = turret_view.transform.unwrap();
    assert!(transform.translation.x > 0.5 && transform.translation.yz() == Vec2::ZERO, "{transform:?}");
    // Au-delà d'un quart de tour, la même rotation a deux écritures : les angles ne doivent pas sauter de l'une à l'autre.
    let (axis, angle) = transform.rotation.to_axis_angle();
    assert!(axis.abs_diff_eq(Vec3::Y, 1e-4) && angle > 100_f32.to_radians(), "{axis} {angle}");
    assert_eq!(transform.scale, Vec3::ONE);
    Ok(())
}

fn move_cursor(input: &mut Input, (x, y): (f64, f64)) {
    input.window_event(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(x, y) });
}
