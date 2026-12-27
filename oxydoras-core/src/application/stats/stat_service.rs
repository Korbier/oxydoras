use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use crate::application::stats::{Stats, TimeStat};

/// Rassemble les mesures de temps. Une copie désigne le même service : la garder là où il y a quelque chose à mesurer.
///
/// Seule la somme de la seconde en cours est gardée, pas chaque mesure : mesurer coûte très peu.
#[derive(Debug, Clone, Default)]
pub struct StatService {
    measures: Arc<Mutex<Measures>>,
}

#[derive(Debug, Default)]
struct Measures {
    cpu: Vec<Timer>,
    gpu: Vec<Timer>,

    frame_count: u32,
    elapsed: Duration,
    worst_frame: Duration,

    latest: Arc<Stats>,
}

/// Une étape mesurée. Elle garde sa place dans la liste : un `ScopedTimer` la retrouve par son numéro.
#[derive(Debug)]
struct Timer {
    name: String,
    was_used: bool,
    frame: Duration,
    total: Duration,
    worst: Duration,
}

/// Arrête sa mesure quand il est détruit, à la fin du bloc.
#[derive(Debug)]
#[must_use = "sans variable, la mesure s'arrête tout de suite : écrire `let _timer = ...`"]
pub struct ScopedTimer<'a> {
    service: &'a StatService,
    index: usize,
    start: Instant,
}

impl StatService {
    /// Tous les combien les résultats changent : plus souvent, ils seraient illisibles.
    const PERIOD: Duration = Duration::from_secs(1);

    /// Mesure le temps du CPU jusqu'à la destruction du résultat.
    pub fn scoped_timer(&self, name: &str) -> ScopedTimer<'_> {
        // La place est prise dès le début : une étape passe ainsi avant celles qu'elle contient.
        let index = timer_index(&mut self.lock().cpu, name);
        ScopedTimer { service: self, index, start: Instant::now() }
    }

    /// Ajoute une durée du CPU déjà connue.
    pub fn record_cpu(&self, name: &str, duration: Duration) {
        let timers = &mut self.lock().cpu;
        let index = timer_index(timers, name);
        timers[index].add(duration);
    }

    /// Ajoute une durée du GPU. Le render graph le fait pour ses passes, quelques images après les avoir dessinées.
    pub fn record_gpu(&self, name: &str, duration: Duration) {
        let timers = &mut self.lock().gpu;
        let index = timer_index(timers, name);
        timers[index].add(duration);
    }

    /// Une image est finie. `elapsed` : le temps passé depuis la précédente.
    pub fn end_frame(&self, elapsed: Duration) {
        let mut guard = self.lock();
        let measures = &mut *guard;
        measures.frame_count += 1;
        measures.elapsed += elapsed;
        measures.worst_frame = measures.worst_frame.max(elapsed);
        for timer in measures.cpu.iter_mut().chain(&mut measures.gpu) {
            timer.end_frame();
        }
        if measures.elapsed < Self::PERIOD {
            return;
        }

        let frame_count = measures.frame_count;
        measures.latest = Arc::new(Stats {
            frame: TimeStat { name: "image".to_string(), average: measures.elapsed / frame_count, worst: measures.worst_frame },
            cpu: finish_all(&mut measures.cpu, frame_count),
            gpu: finish_all(&mut measures.gpu, frame_count),
        });
        (measures.frame_count, measures.elapsed, measures.worst_frame) = (0, Duration::ZERO, Duration::ZERO);
    }

    /// Les derniers résultats.
    pub fn latest(&self) -> Arc<Stats> {
        self.lock().latest.clone()
    }

    fn lock(&self) -> MutexGuard<'_, Measures> {
        self.measures.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for ScopedTimer<'_> {
    fn drop(&mut self) {
        let duration = self.start.elapsed();
        self.service.lock().cpu[self.index].add(duration);
    }
}

impl Timer {
    fn add(&mut self, duration: Duration) {
        self.was_used = true;
        self.frame += duration;
    }

    fn end_frame(&mut self) {
        self.total += self.frame;
        self.worst = self.worst.max(self.frame);
        self.frame = Duration::ZERO;
    }

    /// Le résultat de la seconde, puis repart de zéro. `None` si l'étape n'a pas tourné.
    fn finish(&mut self, frame_count: u32) -> Option<TimeStat> {
        let stat = self.was_used.then(|| TimeStat { name: self.name.clone(), average: self.total / frame_count, worst: self.worst });
        (self.was_used, self.total, self.worst) = (false, Duration::ZERO, Duration::ZERO);
        stat
    }
}

/// Les résultats, dans l'ordre d'apparition, sauf qu'une étape suit toujours celle dont elle fait partie.
fn finish_all(timers: &mut [Timer], frame_count: u32) -> Vec<TimeStat> {
    let mut stats: Vec<TimeStat> = Vec::with_capacity(timers.len());
    for stat in timers.iter_mut().filter_map(|timer| timer.finish(frame_count)) {
        let family = stat.name.rsplit_once("::").and_then(|(parent, _)| {
            let is_inside = |name: &str| name.strip_prefix(parent).is_some_and(|rest| rest.is_empty() || rest.starts_with("::"));
            stats.iter().rposition(|other| is_inside(&other.name))
        });
        stats.insert(family.map_or(stats.len(), |last| last + 1), stat);
    }
    stats
}

/// Une recherche simple : il n'y a que quelques dizaines de noms, et un nom déjà connu ne crée rien en mémoire.
fn timer_index(timers: &mut Vec<Timer>, name: &str) -> usize {
    timers.iter().position(|timer| timer.name == name).unwrap_or_else(|| {
        timers.push(Timer { name: name.to_string(), was_used: false, frame: Duration::ZERO, total: Duration::ZERO, worst: Duration::ZERO });
        timers.len() - 1
    })
}
