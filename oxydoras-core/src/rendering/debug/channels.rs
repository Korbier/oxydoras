use std::fmt::Debug;
use std::sync::mpsc::{Receiver, Sender, channel};
use tracing::debug;

/// Du jeu vers les panneaux : ce qu'ils doivent afficher et que la [`SceneView`](crate::scene::SceneView) ne contient pas, comme un score.
///
/// Seule la dernière valeur compte. `initial` est celle que les panneaux affichent avant le premier envoi.
///
/// ```
/// use oxydoras_core::rendering::debug::value_channel;
///
/// let (score, mut displayed_score) = value_channel(0);
/// score.send(10);
/// score.send(20);
/// assert_eq!(*displayed_score.latest(), 20);
/// assert_eq!(*displayed_score.latest(), 20, "la valeur reste, même sans nouvel envoi");
/// ```
pub fn value_channel<T: Debug + PartialEq>(initial: T) -> (ValueSender<T>, ValueReader<T>) {
    let (sender, receiver) = channel();
    (ValueSender(sender), ValueReader { receiver, latest: initial })
}

/// Des panneaux vers le jeu : ce qu'ils lui demandent. Toutes les commandes comptent, et arrivent dans l'ordre.
///
/// `C` est en général un enum du jeu.
///
/// ```
/// use oxydoras_core::rendering::debug::command_channel;
///
/// #[derive(Debug, PartialEq)]
/// enum LevelCommand {
///     Restart,
///     SetSpeed(f32),
/// }
///
/// let (sender, receiver) = command_channel();
/// sender.send(LevelCommand::SetSpeed(2.0));
/// sender.send(LevelCommand::Restart);
/// assert_eq!(receiver.read().collect::<Vec<_>>(), [LevelCommand::SetSpeed(2.0), LevelCommand::Restart]);
/// ```
pub fn command_channel<C: Debug>() -> (CommandSender<C>, CommandReader<C>) {
    let (sender, receiver) = channel();
    (CommandSender(sender), CommandReader(receiver))
}

/// Le côté du jeu d'un [`value_channel`]. Une copie envoie aux mêmes panneaux : chaque état du jeu peut avoir la sienne.
#[derive(Debug)]
pub struct ValueSender<T>(Sender<T>);

// Pas de `derive` : il exigerait que `T` soit `Clone` aussi.
impl<T> Clone for ValueSender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Debug + PartialEq> ValueSender<T> {
    /// Peut s'appeler à chaque pas de simulation, même si rien n'a changé.
    pub fn send(&self, value: T) {
        // N'échoue que si les panneaux n'existent plus : le jeu se ferme.
        let _ = self.0.send(value);
    }
}

/// Le côté des panneaux d'un [`value_channel`].
#[derive(Debug)]
pub struct ValueReader<T> {
    receiver: Receiver<T>,
    latest: T,
}

impl<T: Debug + PartialEq> ValueReader<T> {
    /// La dernière valeur envoyée. À appeler à chaque frame, même si le panneau est caché : les envois s'accumuleraient.
    pub fn latest(&mut self) -> &T {
        for value in self.receiver.try_iter() {
            // Le jeu envoie sans cesse la même valeur. Une trace à chaque fois noierait les autres.
            if value != self.latest {
                debug!(target: "gui", "jeu -> interface : {value:?}");
                self.latest = value;
            }
        }
        &self.latest
    }
}

/// Le côté des panneaux d'un [`command_channel`].
#[derive(Debug)]
pub struct CommandSender<C>(Sender<C>);

impl<C: Debug> CommandSender<C> {
    pub fn send(&self, command: C) {
        debug!(target: "gui", "interface -> jeu : {command:?}");
        // N'échoue que si le jeu ne lit plus ses commandes : il se ferme.
        let _ = self.0.send(command);
    }
}

/// Le côté du jeu d'un [`command_channel`].
#[derive(Debug)]
pub struct CommandReader<C>(Receiver<C>);

impl<C: Debug> CommandReader<C> {
    /// Les commandes arrivées depuis le dernier appel. À lire dans [`GameState::input`](crate::application::game_state::GameState::input).
    pub fn read(&self) -> impl Iterator<Item = C> {
        self.0.try_iter().inspect(|command| debug!(target: "gui", "reçu par le jeu : {command:?}"))
    }
}
