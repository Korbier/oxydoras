use std::time::Duration;
use dear_imgui_rs::{Condition, TableColumnFlags, TableColumnWidth, TableFlags, Ui};
use crate::application::stats::{Stats, TimeStat};

const WIDTH: f32 = 380.0;
/// Entre la fenêtre et le bord de l'écran.
const MARGIN: f32 = 20.0;

/// Une fenêtre avec les mesures de [`stats`](crate::application::stats) : le nombre d'images par seconde, puis le temps de chaque étape du CPU et de chaque
/// passe du GPU, en millisecondes.
///
/// À appeler depuis les panneaux du jeu, avec `&view.frame.stats`. Pour l'ouvrir avec une touche : [`StatsPanel`](crate::rendering::debug::StatsPanel).
pub fn stats_window(ui: &Ui, stats: &Stats) {
    stats_window_at(ui, stats, [MARGIN, MARGIN]);
}

/// La même, à droite de l'écran : les panneaux du jeu sont en général à gauche.
pub(super) fn stats_window_on_the_right(ui: &Ui, stats: &Stats) {
    let left = ui.io().display_size()[0] - WIDTH - MARGIN;
    stats_window_at(ui, stats, [left.max(MARGIN), MARGIN]);
}

fn stats_window_at(ui: &Ui, stats: &Stats, position: [f32; 2]) {
    ui.window("Performances").position(position, Condition::FirstUseEver).size([WIDTH, 420.0], Condition::FirstUseEver).build(|| {
        if stats.frame.average.is_zero() {
            ui.text("Première mesure dans une seconde...");
            return;
        }
        ui.text(format!("{:.0} images par seconde", stats.frames_per_second()));
        ui.text(format!("Une image : {} ms, la plus lente : {} ms", milliseconds(stats.frame.average), milliseconds(stats.frame.worst)));
        time_table(ui, "CPU", &stats.cpu);
        if stats.gpu.is_empty() {
            ui.text("Ce GPU ne sait pas mesurer son temps.");
        } else {
            time_table(ui, "GPU", &stats.gpu);
        }
    });
}

fn time_table(ui: &Ui, title: &str, times: &[TimeStat]) {
    let Some(_table) = ui.begin_table_with_flags(title, 3, TableFlags::ROW_BG | TableFlags::BORDERS_INNER_V) else {
        return;
    };
    // Les noms ont deux fois plus de place que les nombres.
    for (name, weight) in [(title, 2.0), ("moyenne", 1.0), ("maximum", 1.0)] {
        ui.table_setup_column(name, TableColumnFlags::NONE, Some(TableColumnWidth::Stretch(weight)));
    }
    ui.table_headers_row();
    for time in times {
        // `rendu::interface` s'affiche sous `rendu`, décalé.
        let (depth, name) = (time.name.matches("::").count(), time.name.rsplit("::").next().unwrap_or(&time.name));
        for text in [format!("{}{name}", "  ".repeat(depth)), milliseconds(time.average), milliseconds(time.worst)] {
            ui.table_next_column();
            ui.text(text);
        }
    }
}

fn milliseconds(duration: Duration) -> String {
    format!("{:.2}", duration.as_secs_f64() * 1000.0)
}
