use std::collections::BTreeMap;
use bevy_ecs::prelude::Entity;
use dear_imgui_rs::{ColorDataType, Condition, StyleColor, TreeNodeId, Ui};
use glam::{EulerRot, Quat, Vec3};
use crate::rendering::asset::{Handle, Material};
use crate::scene::{AnimationView, EntityView, Light, LightKind, SceneEdit, SceneView};

/// Une fenêtre avec l'arbre des entités. Un clic sur une entité montre ses composants, à modifier en faisant glisser les nombres, ou en tapant
/// dedans après un Ctrl+clic.
///
/// Seuls les composants du moteur y sont : ceux du jeu n'apparaissent pas. Et si un système du jeu change la même chose à chaque pas, c'est lui
/// qui gagne.
///
/// Ce qu'il montre vient de [`Scene::list_entities`](crate::scene::Scene::list_entities). Ce qu'il change repart par le canal du jeu, jusqu'à
/// [`Scene::apply`](crate::scene::Scene::apply) :
///
/// ```
/// use oxydoras_core::rendering::debug::{CommandSender, SceneInspector, Ui};
/// use oxydoras_core::scene::{SceneEdit, SceneView};
///
/// #[derive(Debug)]
/// enum LevelCommand {
///     EditScene(SceneEdit), // l'état appelle `self.scene.apply(edit)`
/// }
///
/// fn panels(commands: CommandSender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
///     let mut inspector = SceneInspector::default(); // garde l'entité choisie
///     move |ui, view| {
///         if let Some(edit) = inspector.show(ui, view) {
///             commands.send(LevelCommand::EditScene(edit));
///         }
///     }
/// }
/// ```
#[derive(Debug, Default)]
pub struct SceneInspector {
    selected: Option<Entity>,
    angles: Option<Angles>,
}

/// Les angles affichés pour une rotation, en degrés.
///
/// Plusieurs séries d'angles donnent la même rotation. Les recalculer à chaque frame ferait sauter les nombres pendant qu'on les change.
#[derive(Debug, Clone, Copy)]
struct Angles {
    entity: Entity,
    rotation: Quat,
    degrees: Vec3,
}

impl SceneInspector {
    /// À appeler à chaque frame depuis les panneaux du jeu. N'affiche rien si [`SceneView::entities`] est `None`.
    pub fn show(&mut self, ui: &Ui, view: &SceneView) -> Option<SceneEdit> {
        let entities = view.entities.as_ref()?;
        let window = ui.window("Scène").position([20.0, 20.0], Condition::FirstUseEver).size([360.0, 520.0], Condition::FirstUseEver);
        window.build(|| {
            ui.text(format!("Entités : {}, objets dessinés : {}, lumières : {}", entities.len(), view.objects.len(), view.lights.len()));
            let selected = entities.iter().find(|entity| Some(entity.entity) == self.selected);
            // L'arbre a sa propre barre de défilement : les composants restent visibles dessous.
            let light = if selected.is_some_and(|entity| entity.light.is_some()) { 120.0 } else { 0.0 };
            let animation = if selected.is_some_and(|entity| entity.animation.is_some()) { 95.0 } else { 0.0 };
            let components = 175.0 + light + animation;
            let height = (ui.content_region_avail()[1] - components).max(80.0);
            ui.child_window("arbre").size([0.0, height]).border(true).build(|| {
                let mut rest = &entities[..];
                while !rest.is_empty() {
                    rest = self.tree(ui, rest, false);
                }
            });
            let Some(entity) = entities.iter().find(|entity| Some(entity.entity) == self.selected) else {
                ui.text_disabled("Clique sur une entité pour voir ses composants.");
                return None;
            };
            self.components(ui, entity, entities)
        })?
    }

    /// Affiche la première entité et ses descendants. Renvoie les suivantes.
    fn tree<'a>(&mut self, ui: &Ui, entities: &'a [EntityView], parent_hidden: bool) -> &'a [EntityView] {
        let (entity, rest) = entities.split_first().expect("vérifié par l'appelant");
        let (mut children, next) = rest.split_at(rest.iter().take_while(|other| other.depth > entity.depth).count());
        let hidden = parent_hidden || entity.hidden;

        // En gris, ce qui n'est pas dessiné.
        let color = hidden.then(|| ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled)));
        // Le numéro distingue deux entités du même nom.
        let id = TreeNodeId::<&str>::Int(entity.entity.index_u32() as i32);
        let node = ui.tree_node_config(id).label(label(entity)).leaf(children.is_empty()).selected(self.selected == Some(entity.entity));
        // Un clic choisit l'entité. La flèche, ou un double clic, l'ouvre et la ferme.
        let node = node.default_open(true).open_on_arrow(true).open_on_double_click(true).span_avail_width(true).push();
        drop(color);
        if ui.is_item_clicked() && !ui.is_item_toggled_open() {
            self.selected = Some(entity.entity);
        }
        if node.is_some() {
            while !children.is_empty() {
                children = self.tree(ui, children, hidden);
            }
        }
        next
    }

    fn components(&mut self, ui: &Ui, view: &EntityView, entities: &[EntityView]) -> Option<SceneEdit> {
        let entity = view.entity;
        let mut edit = None;
        ui.separator_with_text(label(view));
        // Sans cela, un nombre en cours de saisie passerait à l'entité choisie ensuite.
        let _id = ui.push_id(entity.index_u32() as i32);

        let mut visible = !view.hidden;
        if ui.checkbox("visible", &mut visible) {
            edit = Some(SceneEdit::SetHidden(entity, !visible));
        }

        if let Some(transform) = view.transform {
            if let Some(translation) = drag(ui, "position", transform.translation, 0.02) {
                edit = Some(SceneEdit::SetTranslation(entity, translation));
            }
            if let Some(degrees) = drag(ui, "rotation", self.degrees(entity, transform.rotation), 0.5) {
                let [x, y, z] = degrees.to_array().map(f32::to_radians);
                let rotation = Quat::from_euler(EulerRot::XYZ, x, y, z);
                self.angles = Some(Angles { entity, rotation, degrees });
                edit = Some(SceneEdit::SetRotation(entity, rotation));
            }
            if let Some(scale) = drag(ui, "taille", transform.scale, 0.01) {
                edit = Some(SceneEdit::SetScale(entity, scale));
            }
        }

        if let Some(appearance) = view.appearance {
            if let Some(material) = material_choice(ui, appearance.material, entities) {
                edit = Some(SceneEdit::SetMaterial(entity, material));
            }
            ui.text(format!("{:?}", appearance.mesh));
        }

        if let Some(light) = view.light
            && let Some(light) = edit_light(ui, light)
        {
            edit = Some(SceneEdit::SetLight(entity, light));
        }

        if let Some(animation) = &view.animation
            && let Some(change) = edit_animation(ui, entity, animation)
        {
            edit = Some(change);
        }
        edit
    }

    /// Les mêmes angles que dans un fichier de scène.
    fn degrees(&mut self, entity: Entity, rotation: Quat) -> Vec3 {
        if let Some(angles) = self.angles
            && angles.entity == entity
            && angles.rotation == rotation
        {
            return angles.degrees;
        }
        let (x, y, z) = rotation.to_euler(EulerRot::XYZ);
        // `+ 0.0` change -0 en 0.
        let degrees = Vec3::new(x, y, z).map(|angle| angle.to_degrees() + 0.0);
        self.angles = Some(Angles { entity, rotation, degrees });
        degrees
    }
}

fn label(view: &EntityView) -> String {
    view.name.clone().unwrap_or_else(|| format!("entité {}", view.entity.index_u32()))
}

/// Trois nombres à faire glisser. `speed` : le changement pour un pixel.
fn drag(ui: &Ui, label: &str, value: Vec3, speed: f32) -> Option<Vec3> {
    let mut values = value.to_array();
    ui.drag_float_config(label).speed(speed).build_array(&mut values).then(|| values.into())
}

/// Les réglages d'une lumière, avec les mêmes unités que dans un fichier de scène. `None` si rien n'a changé.
fn edit_light(ui: &Ui, mut light: Light) -> Option<Light> {
    let name = match light.kind {
        LightKind::Directional => "directionnelle",
        LightKind::Point { .. } => "ponctuelle",
        LightKind::Spot { .. } => "projecteur",
    };
    ui.text(format!("lumière : {name}"));

    let mut color = light.color.to_array();
    // De 0 à 1, comme dans le fichier, et non de 0 à 255.
    let mut changed = ui.color_edit3_config("couleur", &mut color).data_type(ColorDataType::Float).build();
    light.color = color.into();
    changed |= ui.drag_float_config("intensité").speed(0.05).range(0.0, f32::MAX).build(&mut light.intensity);
    // Un nombre tapé avec Ctrl+clic échappe aux limites du curseur.
    light.intensity = light.intensity.max(0.0);

    if let LightKind::Point { range } | LightKind::Spot { range, .. } = &mut light.kind {
        changed |= ui.drag_float_config("portée").speed(0.05).range(0.01, f32::MAX).build(range);
        *range = range.max(0.01);
    }
    if let LightKind::Spot { inner_angle, outer_angle, .. } = &mut light.kind {
        let (mut inner, mut outer) = (inner_angle.to_degrees(), outer_angle.to_degrees());
        // Deux nombres, dont le premier ne peut pas dépasser le second.
        if ui.drag_float_range2_config("cône").speed(0.2).range(0.0, 90.0).build(&mut inner, &mut outer) {
            (*inner_angle, *outer_angle) = (inner.clamp(0.0, 90.0).to_radians(), outer.clamp(0.0, 90.0).to_radians());
            changed = true;
        }
    }
    changed.then_some(light)
}

/// Le choix de l'animation. Une fois lancée : son avancement, à faire glisser, sa vitesse et la pause.
fn edit_animation(ui: &Ui, entity: Entity, view: &AnimationView) -> Option<SceneEdit> {
    let mut edit = None;
    if let Some(_combo) = ui.begin_combo("animation", if view.name.is_empty() { "aucune" } else { &view.name }) {
        for name in &view.names {
            if ui.selectable_config(name).selected(*name == view.name).build() {
                edit = Some(SceneEdit::PlayAnimation(entity, name.clone()));
            }
        }
    }
    if view.duration > 0.0 {
        let (mut time, mut speed, mut paused) = (view.time, view.speed, view.paused);
        if ui.slider_config("instant", 0.0, view.duration).build(&mut time) {
            edit = Some(SceneEdit::SeekAnimation(entity, time));
        }
        if ui.drag_float_config("vitesse").speed(0.01).build(&mut speed) {
            edit = Some(SceneEdit::SetAnimationSpeed(entity, speed));
        }
        if ui.checkbox("en pause", &mut paused) {
            edit = Some(SceneEdit::SetAnimationPaused(entity, paused));
        }
    }
    edit
}

/// Les matériaux portés dans la scène. Ils n'ont pas de nom : chacun est montré avec une des entités qui le portent.
fn material_choice(ui: &Ui, current: Handle<Material>, entities: &[EntityView]) -> Option<Handle<Material>> {
    let _combo = ui.begin_combo("matériau", format!("{current:?}"))?;
    let mut wearers = BTreeMap::new();
    for entity in entities {
        if let Some(appearance) = entity.appearance {
            wearers.entry(appearance.material).or_insert(entity);
        }
    }
    let mut choice = None;
    for (material, wearer) in wearers {
        if ui.selectable_config(format!("{material:?}, comme {}", label(wearer))).selected(material == current).build() {
            choice = Some(material);
        }
    }
    choice
}
