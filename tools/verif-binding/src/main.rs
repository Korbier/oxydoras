//! Compare le binding Vulkan au registre Khronos.
//!
//! Usage : `verif-binding --registre <vk.xml> --binding <dossier> [--config <toml>]`
//!
//! Code de sortie : 0 si tout est conforme, 1 s'il reste une erreur, 2 si la vérification n'a pas
//! pu se faire. Sur GitHub Actions, chaque écart devient aussi une annotation sur la ligne fautive.

mod binding;
mod check;
mod registry;
#[cfg(test)]
mod tests;

use check::{Config, Issue, Report, Severity};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage : verif-binding --registre <vk.xml> --binding <dossier> [--config <toml>]";

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("Vérification impossible : {message}");
            if on_github() {
                println!("::error title=Vérification impossible::{}", escape(&message));
            }
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool, String> {
    let (mut registry_path, mut binding_path) = (None, None);
    let mut config_path = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/verif-binding.toml"));
    let mut args = std::env::args().skip(1);
    while let Some(option) = args.next() {
        let value = args.next().map(PathBuf::from).ok_or(USAGE)?;
        match option.as_str() {
            "--registre" => registry_path = Some(value),
            "--binding" => binding_path = Some(value),
            "--config" => config_path = value,
            _ => return Err(USAGE.into()),
        }
    }
    let (registry_path, binding_path) = registry_path.zip(binding_path).ok_or(USAGE)?;

    let read =
        |path: &PathBuf| std::fs::read_to_string(path).map_err(|e| format!("{} : {e}", path.display()));
    let config: Config =
        toml::from_str(&read(&config_path)?).map_err(|e| format!("{} : {e}", config_path.display()))?;
    let registry = registry::Registry::parse(&read(&registry_path)?)?;
    let binding = binding::Binding::read_dir(&binding_path, &binding_path.to_string_lossy())?;
    let report = check::check(&registry, &binding, &config);

    // Un dossier déplacé ou un registre illisible ne doit pas passer pour un binding conforme.
    if report.structures == 0 || report.constants == 0 || report.functions == 0 {
        return Err(format!(
            "rien à comparer ({} structures, {} constantes, {} fonctions) ; vérifie les chemins",
            report.structures, report.constants, report.functions
        ));
    }

    print_text(&report, &registry.header_version);
    if on_github() {
        print_annotations(&report);
    }
    if let Some(path) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(markdown(&report, &registry.header_version).as_bytes()))
            .map_err(|e| format!("résumé GitHub : {e}"))?;
    }
    Ok(count(&report, Severity::Error) == 0)
}

fn count(report: &Report, severity: Severity) -> usize {
    report.issues.iter().filter(|issue| issue.severity == severity).count()
}

fn on_github() -> bool {
    std::env::var_os("GITHUB_ACTIONS").is_some()
}

fn totals(report: &Report, version: &str) -> String {
    format!(
        "{} structures, {} constantes et {} fonctions comparées à Vulkan 1.4.{version} : \
         {} erreur(s), {} avertissement(s).",
        report.structures,
        report.constants,
        report.functions,
        count(report, Severity::Error),
        count(report, Severity::Warning)
    )
}

fn print_text(report: &Report, version: &str) {
    for Issue { severity, at, element, message } in &report.issues {
        let label = match severity {
            Severity::Error => "ERREUR",
            Severity::Warning => "avertissement",
        };
        println!("{label} {}:{} {element} : {message}", at.file, at.line);
    }
    println!("\n{}", totals(report, version));
}

fn print_annotations(report: &Report) {
    for Issue { severity, at, element, message } in &report.issues {
        let level = match severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let (message, title) = (escape(message), escape(element).replace(':', "%3A").replace(',', "%2C"));
        println!("::{level} file={},line={},title={title}::{message}", at.file, at.line.max(1));
    }
}

/// GitHub lit une annotation par ligne : on code les caractères qui la couperaient.
fn escape(text: &str) -> String {
    text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
}

/// Résumé affiché sur la page de l'exécution. GitHub limite le nombre d'annotations : c'est ici
/// que la liste est complète.
fn markdown(report: &Report, version: &str) -> String {
    let verdict = match count(report, Severity::Error) {
        0 => "✅ Binding conforme",
        _ => "❌ Binding non conforme",
    };
    let mut out = format!("## {verdict}\n\n{}\n", totals(report, version));
    let link = |file: &str, line: usize| {
        let short = file.rsplit('/').next().unwrap_or(file);
        let variable = |name| std::env::var(name).ok();
        match (variable("GITHUB_SERVER_URL"), variable("GITHUB_REPOSITORY"), variable("GITHUB_SHA")) {
            (Some(server), Some(repository), Some(sha)) if line > 0 => {
                format!("[{short}:{line}]({server}/{repository}/blob/{sha}/{file}#L{line})")
            }
            _ => format!("{short}:{line}"),
        }
    };
    for (severity, title) in [(Severity::Error, "Erreurs"), (Severity::Warning, "Avertissements")] {
        if count(report, severity) == 0 {
            continue;
        }
        let _ = write!(out, "\n### {title}\n\n| Où | Élément | Écart |\n| --- | --- | --- |\n");
        for issue in report.issues.iter().filter(|issue| issue.severity == severity) {
            let message = issue.message.replace('|', "\\|").replace('*', "\\*");
            let place = link(&issue.at.file, issue.at.line);
            let _ = writeln!(out, "| {place} | `{}` | {message} |", issue.element);
        }
    }
    out
}
