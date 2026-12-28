//! Exemple : faire communiquer le jeu et son interface, et suivre leurs échanges dans les traces.
//!
//! Deux canaux, un par sens : `value_channel` montre une valeur du jeu aux panneaux, `command_channel` rapporte leurs demandes au jeu.

use std::io::{Read, pipe};
use std::sync::Mutex;

use oxydoras_core::rendering::debug::{command_channel, value_channel};
use tracing::subscriber::with_default;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hud {
    score: u32,
}

#[derive(Debug, PartialEq)]
enum Command {
    Jump,
    SetSpeed(f32),
}

/// Ce que `run` écrit dans les traces, une par ligne, sans la date.
fn traces(run: impl FnOnce()) -> Vec<String> {
    let (mut reader, writer) = pipe().unwrap();
    let subscriber = tracing_subscriber::fmt().with_max_level(tracing::Level::DEBUG).with_writer(Mutex::new(writer)).with_ansi(false).without_time().finish();
    // Détruit `subscriber` en sortant, et ferme donc le tuyau : la lecture sait où s'arrêter.
    with_default(subscriber, run);
    let mut output = String::new();
    reader.read_to_string(&mut output).unwrap();
    output.lines().map(|line| line.trim().to_string()).collect()
}

#[test]
fn panels_see_the_latest_value() {
    let (sender, mut reader) = value_channel(Hud { score: 0 });
    assert_eq!(reader.latest().score, 0, "la valeur de départ, avant tout envoi");

    // Deux pas de simulation dans la même image.
    sender.send(Hud { score: 10 });
    sender.send(Hud { score: 20 });
    assert_eq!(reader.latest().score, 20);
    assert_eq!(reader.latest().score, 20, "rien de nouveau : la valeur reste");
}

/// La partie et le menu pause, par exemple, parlent au même panneau.
#[test]
fn every_state_can_send_values() {
    let (game, mut reader) = value_channel(Hud { score: 0 });
    let pause = game.clone();
    game.send(Hud { score: 10 });
    pause.send(Hud { score: 30 });
    assert_eq!(reader.latest().score, 30);

    drop((game, pause));
    assert_eq!(reader.latest().score, 30, "la valeur survit au jeu");
}

#[test]
fn the_game_reads_every_command_in_order() {
    let (sender, reader) = command_channel();
    assert_eq!(reader.read().count(), 0);

    sender.send(Command::SetSpeed(2.0));
    sender.send(Command::Jump);
    sender.send(Command::Jump);
    assert_eq!(reader.read().collect::<Vec<_>>(), [Command::SetSpeed(2.0), Command::Jump, Command::Jump]);
    assert_eq!(reader.read().count(), 0, "une commande n'est lue qu'une fois");
}

/// Quand le jeu se ferme, un des deux côtés disparaît avant l'autre.
#[test]
fn sending_to_nobody_is_not_an_error() {
    let (commands, reader) = command_channel();
    drop(reader);
    commands.send(Command::Jump);

    let (values, reader) = value_channel(Hud { score: 0 });
    drop(reader);
    values.send(Hud { score: 10 });
}

/// Le jeu envoie son score 60 fois par seconde : seuls les changements méritent une trace.
#[test]
fn a_value_is_traced_when_it_changes() {
    let traces = traces(|| {
        let (sender, mut reader) = value_channel(Hud { score: 0 });
        for score in [0, 10, 10, 10, 20] {
            sender.send(Hud { score });
            reader.latest();
        }
    });
    assert_eq!(traces, ["DEBUG gui: jeu -> interface : Hud { score: 10 }", "DEBUG gui: jeu -> interface : Hud { score: 20 }"]);
}

/// Deux traces par commande. Sans la seconde, l'état en cours ne lit pas le canal.
#[test]
fn a_command_is_traced_on_both_sides() {
    let traces = traces(|| {
        let (sender, reader) = command_channel();
        sender.send(Command::Jump);
        reader.read().for_each(drop);
        sender.send(Command::SetSpeed(2.0));
    });
    assert_eq!(traces, ["DEBUG gui: interface -> jeu : Jump", "DEBUG gui: reçu par le jeu : Jump", "DEBUG gui: interface -> jeu : SetSpeed(2.0)"]);
}
