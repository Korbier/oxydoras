//! Exemple : mesurer où passe le temps d'une image, sur le CPU et sur le GPU.
//!
//! Dans un jeu, `Application` appelle `end_frame` à chaque image. Ici, le test s'en charge, avec des durées choisies.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use common::{assert_no_validation_message, create_context};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::{Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_core::application::stats::{StatService, TimeStat};

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

fn stat(name: &str, average: u64, worst: u64) -> TimeStat {
    TimeStat { name: name.to_string(), average: ms(average), worst: ms(worst) }
}

#[test]
fn averages_a_second() {
    let stats = StatService::default();
    assert_eq!(stats.latest().frames_per_second(), 0.0, "rien pendant la première seconde");

    // Trois images de 250 ms, puis une saccade de 450 ms.
    for (elapsed, physics) in [(250, 10), (250, 10), (250, 10), (450, 50)] {
        // La simulation tourne deux fois par image : les deux durées comptent.
        stats.record_cpu("simulation", ms(physics));
        stats.record_cpu("simulation", ms(physics));
        stats.record_cpu("vue", ms(2));
        stats.record_gpu("scène", ms(8));
        stats.end_frame(ms(elapsed));
    }

    let latest = stats.latest();
    assert_eq!(latest.frame, stat("image", 300, 450));
    assert_eq!(latest.cpu, [stat("simulation", 40, 100), stat("vue", 2, 2)]);
    assert_eq!(latest.gpu, [stat("scène", 8, 8)]);
    assert!((latest.frames_per_second() - 3.333).abs() < 0.01);

    // La seconde suivante repart de zéro, et une étape qui n'a pas tourné n'est plus là.
    stats.record_cpu("vue", ms(4));
    stats.end_frame(ms(500));
    assert_eq!(stats.latest(), latest, "pas encore une seconde");
    stats.end_frame(ms(500));
    assert_eq!(stats.latest().cpu, [stat("vue", 2, 4)]);
    assert!(stats.latest().gpu.is_empty());
}

/// Le moteur, puis le jeu : la mesure du jeu va quand même sous celle dont elle fait partie.
#[test]
fn groups_the_parts_of_a_step() {
    let stats = StatService::default();
    for name in ["simulation", "vue", "simulation::ennemis", "simulateur::vent", "simulation::ennemis::chemins", "simulation::joueur"] {
        stats.record_cpu(name, ms(1));
    }
    stats.end_frame(ms(1000));
    let latest = stats.latest();
    let names: Vec<_> = latest.cpu.iter().map(|stat| stat.name.as_str()).collect();
    assert_eq!(names, ["simulation", "simulation::ennemis", "simulation::ennemis::chemins", "simulation::joueur", "vue", "simulateur::vent"]);
}

#[test]
fn times_a_block_of_code() {
    let stats = StatService::default();
    // Une copie désigne le même service.
    let copy = stats.clone();
    {
        let _whole = stats.scoped_timer("chargement");
        let _part = copy.scoped_timer("chargement::textures");
        thread::sleep(ms(5));
    }
    stats.end_frame(ms(1000));

    let latest = stats.latest();
    let [whole, part] = &latest.cpu[..] else { panic!("{latest:?}") };
    assert_eq!((whole.name.as_str(), part.name.as_str()), ("chargement", "chargement::textures"), "l'ordre des débuts, pas des fins");
    assert!(part.average >= ms(5) && whole.average >= part.average, "{latest:?}");
}

/// Une passe qui ne dessine rien.
struct EmptyPass {
    name: &'static str,
    window: GraphImage,
}

impl Pass for EmptyPass {
    fn name(&self) -> &str {
        self.name
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.window]
    }

    fn record(&mut self, _frame: &PassFrame, _shared: &()) -> Result<(), GameError> {
        Ok(())
    }
}

struct GraphRenderer(Rc<RefCell<RenderGraph>>);

impl Renderer for GraphRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.0.borrow_mut().execute(frame, &())
    }
}

/// Le render graph mesure chaque passe tout seul, même ajoutée en cours de route.
#[test]
fn times_every_pass() -> Result<(), CoreError> {
    let Some(context) = create_context()? else { return Ok(()) };
    let graph = Rc::new(RefCell::new(None));
    let created = graph.clone();
    let description = PresenterDescription { width: 64, height: 64, vsync: false, frames_in_flight: 2 };
    let create = move |context: &RenderContext| -> Result<Box<dyn Renderer>, GameError> {
        let mut graph = RenderGraph::new(context);
        graph.add_pass(EmptyPass { name: "scène", window: graph.window() })?;
        let graph = Rc::new(RefCell::new(graph));
        *created.borrow_mut() = Some(graph.clone());
        Ok(Box::new(GraphRenderer(graph)))
    };
    let stats = StatService::default();
    let mut presenter = Presenter::new(context, &description, Box::new(create))?.with_stat_service(stats.clone());
    let graph = graph.take().expect("créé par `Presenter::new`");

    // Les noms des passes mesurées. Sur le CPU, le `Presenter` a aussi ses mesures, comme l'attente de l'écran.
    let mut draw_a_second = || -> Result<_, CoreError> {
        for _ in 0..4 {
            presenter.draw(64, 64, &SceneView::default())?;
            stats.end_frame(ms(250));
        }
        let latest = stats.latest();
        let is_measured = |pass: &&str| latest.cpu.iter().any(|stat| stat.name == format!("rendu::{pass}"));
        let cpu: Vec<_> = ["scène", "interface"].into_iter().filter(is_measured).collect();
        Ok((cpu, latest.gpu.iter().map(|stat| stat.name.clone()).collect::<Vec<_>>()))
    };
    let expect = |names: &[&'static str]| (names.to_vec(), names.iter().map(|name| name.to_string()).collect::<Vec<_>>());
    assert_eq!(draw_a_second()?, expect(&["scène"]));

    let window = graph.borrow().window();
    graph.borrow_mut().add_pass(EmptyPass { name: "interface", window })?;
    assert_eq!(draw_a_second()?, expect(&["scène", "interface"]));

    drop(presenter); // attend le GPU
    drop(graph);
    assert_no_validation_message();
    Ok(())
}
