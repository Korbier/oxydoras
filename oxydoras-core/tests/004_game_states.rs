//! Exemple : passer d'un état du jeu à un autre.
//!
//! Il n'y a pas de boucle de jeu : le test appelle lui-même `input` et `update`, et chaque état note ce qui lui arrive.

use std::cell::RefCell;
use std::error::Error;
use std::io::{self, Read};
use std::rc::Rc;
use std::time::Duration;

use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands, GameStateManager};
use oxydoras_core::input::{ElementState, Input, KeyCode};
use oxydoras_ext_vulkan::errors::vk_error::VkError;

const STEP: Duration = Duration::from_millis(10);

/// Ce qui est arrivé aux états, dans l'ordre.
#[derive(Clone, Default)]
struct Journal(Rc<RefCell<Vec<String>>>);

impl Journal {
    fn write(&self, state: &str, event: &str) {
        self.0.borrow_mut().push(format!("{state} {event}"));
    }

    /// Rend ce qui a été noté depuis le dernier appel.
    fn take(&self) -> Vec<String> {
        self.0.take()
    }
}

type Action = fn(&Journal, &mut GameStateCommands) -> Result<(), GameError>;

/// Un état qui note tout, et dont chaque test choisit le comportement.
struct TestState {
    name: &'static str,
    journal: Journal,
    blocks_update_below: bool,
    on_enter: Result<(), &'static str>,
    on_exit: Result<(), &'static str>,
    input: Action,
    update: Action,
}

impl TestState {
    fn new(name: &'static str, journal: &Journal) -> Self {
        Self {
            name,
            journal: journal.clone(),
            blocks_update_below: true,
            on_enter: Ok(()),
            on_exit: Ok(()),
            input: |_, _| Ok(()),
            update: |_, _| Ok(()),
        }
    }

    fn boxed(name: &'static str, journal: &Journal) -> Box<Self> {
        Box::new(Self::new(name, journal))
    }
}

impl GameState for TestState {
    fn on_enter(&mut self) -> Result<(), GameError> {
        self.journal.write(self.name, "enter");
        Ok(self.on_enter?)
    }

    fn on_exit(&mut self) -> Result<(), GameError> {
        self.journal.write(self.name, "exit");
        Ok(self.on_exit?)
    }

    fn input(&mut self, _: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.journal.write(self.name, "input");
        (self.input)(&self.journal, commands)
    }

    fn update(&mut self, _: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.journal.write(self.name, "update");
        (self.update)(&self.journal, commands)
    }

    fn blocks_update_below(&self) -> bool {
        self.blocks_update_below
    }
}

#[test]
fn pauses_and_resumes_a_level() {
    struct Level;
    struct Pause;

    impl GameState for Level {
        fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
            if frame.input.is_key_pressed(KeyCode::Escape) {
                commands.push(Box::new(Pause));
            }
            if frame.input.is_key_pressed(KeyCode::KeyQ) {
                commands.clear();
            }
            Ok(())
        }
    }

    impl GameState for Pause {
        fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
            if frame.input.is_key_pressed(KeyCode::Escape) {
                commands.pop();
            }
            Ok(())
        }
    }

    let mut manager = GameStateManager::new(Box::new(Level)).unwrap();
    let mut press = |key| {
        let mut input = Input::default();
        input.key_event(key, ElementState::Pressed);
        manager.input(&FrameContext { input: input.take_view(), ..FrameContext::default() }).unwrap();
        manager.is_running()
    };

    assert!(press(KeyCode::Escape)); // la pause s'ouvre
    assert!(press(KeyCode::KeyQ)); // elle seule reçoit les entrées, et ignore Q
    assert!(press(KeyCode::Escape)); // elle se ferme
    assert!(!press(KeyCode::KeyQ)); // la partie reçoit de nouveau les entrées, et quitte
}

#[test]
fn replaces_a_state() {
    let journal = Journal::default();
    let menu = TestState {
        input: |journal, commands| {
            commands.pop();
            commands.push(TestState::boxed("level", journal));
            Ok(())
        },
        ..TestState::new("menu", &journal)
    };
    let mut manager = GameStateManager::new(Box::new(menu)).unwrap();

    // Dans l'ordre demandé : le menu part, puis la partie arrive.
    manager.input(&FrameContext::default()).unwrap();
    manager.update(STEP).unwrap();
    assert_eq!(journal.take(), ["menu enter", "menu input", "menu exit", "level enter", "level update"]);
}

#[test]
fn chooses_who_advances() {
    let open_pause: Action = |journal, commands| {
        commands.push(TestState::boxed("pause", journal));
        Ok(())
    };
    let show_score: Action = |journal, commands| {
        commands.push(Box::new(TestState { blocks_update_below: false, ..TestState::new("score", journal) }));
        Ok(())
    };
    let updated_states = |level_blocks, input| {
        let journal = Journal::default();
        let level = TestState { blocks_update_below: level_blocks, input, ..TestState::new("level", &journal) };
        let mut manager = GameStateManager::new(Box::new(level)).unwrap();
        manager.input(&FrameContext::default()).unwrap();
        journal.take();
        manager.update(STEP).unwrap();
        journal.take()
    };

    assert_eq!(updated_states(true, open_pause), ["pause update"]);
    assert_eq!(updated_states(true, show_score), ["level update", "score update"]);

    // Ce que répond l'état du bas ne change rien : il n'a personne en dessous.
    assert_eq!(updated_states(false, show_score), ["level update", "score update"]);
}

#[test]
fn applies_a_command_before_the_next_step() {
    let journal = Journal::default();
    let level = TestState {
        update: |journal, commands| {
            commands.push(TestState::boxed("game over", journal));
            Ok(())
        },
        ..TestState::new("level", &journal)
    };
    let mut manager = GameStateManager::new(Box::new(level)).unwrap();

    // Une frame de trois pas : l'écran de fin n'est demandé qu'une fois, car il arrête la partie dès le deuxième.
    for _ in 0..3 {
        manager.update(STEP).unwrap();
    }
    assert_eq!(journal.take(), ["level enter", "level update", "game over enter", "game over update", "game over update"]);
}

#[test]
fn exits_every_state_when_the_game_closes() {
    let journal = Journal::default();
    let level = TestState {
        input: |journal, commands| {
            commands.push(Box::new(TestState { on_exit: Err("sauvegarde impossible"), ..TestState::new("pause", journal) }));
            Ok(())
        },
        ..TestState::new("level", &journal)
    };
    let mut manager = GameStateManager::new(Box::new(level)).unwrap();
    manager.input(&FrameContext::default()).unwrap();
    journal.take();

    // La pause échoue, mais la partie est quand même prévenue.
    let error = manager.clear().unwrap_err();
    assert_eq!(error.source().unwrap().to_string(), "sauvegarde impossible");
    assert_eq!(journal.take(), ["pause exit", "level exit"]);
    assert!(!manager.is_running());
}

/// Une fonction ne renvoie qu'une erreur : les autres vont dans les journaux.
#[test]
fn logs_the_errors_it_cannot_return() {
    let journal = Journal::default();
    let level = TestState {
        input: |journal, commands| {
            commands.push(Box::new(TestState { on_exit: Err("réseau coupé"), ..TestState::new("pause", journal) }));
            Ok(())
        },
        on_exit: Err("sauvegarde impossible"),
        ..TestState::new("level", &journal)
    };
    let mut manager = GameStateManager::new(Box::new(level)).unwrap();
    manager.input(&FrameContext::default()).unwrap();

    let (mut reader, writer) = io::pipe().unwrap();
    let subscriber = tracing_subscriber::fmt().with_writer(move || writer.try_clone().unwrap()).finish();
    let error = tracing::subscriber::with_default(subscriber, || manager.clear()).unwrap_err();
    let mut logs = String::new();
    reader.read_to_string(&mut logs).unwrap();

    assert_eq!(error.source().unwrap().to_string(), "réseau coupé");
    assert!(logs.contains("ERROR") && logs.contains("sauvegarde impossible"), "{logs}");
}

#[test]
fn does_not_keep_a_state_that_failed_to_enter() {
    let journal = Journal::default();
    let level = TestState {
        input: |journal, commands| {
            commands.push(Box::new(TestState { on_enter: Err("niveau introuvable"), ..TestState::new("next", journal) }));
            Ok(())
        },
        ..TestState::new("level", &journal)
    };
    let mut manager = GameStateManager::new(Box::new(level)).unwrap();
    assert!(manager.input(&FrameContext::default()).is_err());
    journal.take();

    manager.clear().unwrap();
    assert_eq!(journal.take(), ["level exit"]);
}

#[test]
fn passes_on_the_errors_of_the_game() {
    let fail_with = |update: Action| {
        let state = TestState { update, ..TestState::new("level", &Journal::default()) };
        GameStateManager::new(Box::new(state)).unwrap().update(STEP).unwrap_err()
    };

    // Une erreur que le moteur ne connaît pas : `source` la rend telle quelle.
    let error = fail_with(|_, _| Ok("douze".parse::<u32>().map(drop)?));
    assert!(matches!(&error, CoreError::Game { .. }));
    assert!(error.source().is_some_and(|cause| cause.is::<std::num::ParseIntError>()));

    // Une erreur du moteur ou de Vulkan traverse l'état sans changer.
    assert!(matches!(fail_with(|_, _| Err(VkError::DeviceNotFound)?), CoreError::Vulkan(VkError::DeviceNotFound)));
    let error = fail_with(|_, _| Err(CoreError::from(VkError::DeviceNotFound).into()));
    assert!(matches!(error, CoreError::Vulkan(VkError::DeviceNotFound)));
}
