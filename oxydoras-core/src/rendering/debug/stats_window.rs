use std::time::Duration;
use dear_imgui_rs::{Condition, TableColumnFlags, TableColumnWidth, TableFlags, Ui};
use crate::application::stats::{Stats, TimeStat};

/// Une fenêtre avec les mesures de [`stats`](crate::application::stats) : le nombre d'images par seconde, puis le temps de chaque étape du CPU et de chaque
/// passe du GPU, en millisecondes.
///
/// À appeler depuis les panneaux du jeu, avec `&view.frame.stats`.
pub fn stats_window(ui: &Ui, stats: &Stats) {
    ui.window("Performances").position([20.0, 20.0], Condition::FirstUseEver).size([380.0, 420.0], Condition::FirstUseEver).build(|| {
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
