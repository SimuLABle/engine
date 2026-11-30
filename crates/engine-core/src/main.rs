// ============================================================
// MAIN.RS
// ============================================================
//
// Point d'entrée en ligne de commande
//
// ```
// engine-core <dossier_scripts> [--out-dir <dossier>]
// ```
//
// Le dossier de scripts doit contenir : env.rhai, constraints.rhai, init.rhai et update.rhai
//

use engine_core::{export, runner, scripts};

use std::error::Error;
use std::path::PathBuf;

const USAGE: &str = "Usage : engine-core <dossier_scripts> [--out-dir <dossier>]";

struct Cli {
    scripts_dir: PathBuf,
    out_dir: PathBuf,
}

fn parse_args() -> Result<Cli, String> {
    let mut args = std::env::args().skip(1);

    let mut scripts_dir: Option<PathBuf> = None;
    let mut out_dir = PathBuf::from(".");

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out-dir" | "-o" => {
                let value = args.next().ok_or("--out-dir attend un dossier")?;

                out_dir = PathBuf::from(value);
            }

            "--help" | "-h" => {
                println!("{}", USAGE);
                std::process::exit(0);
            }

            other if other.starts_with('-') => {
                return Err(format!("Option inconnue : {}\n{}", other, USAGE));
            }

            other => {
                if scripts_dir.is_some() {
                    return Err(format!("Un seul dossier de scripts est attendu\n{}", USAGE));
                }

                scripts_dir = Some(PathBuf::from(other));
            }
        }
    }

    let scripts_dir = scripts_dir.ok_or(USAGE)?;

    Ok(Cli {
        scripts_dir,
        out_dir,
    })
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = parse_args()?;

    // chargement des scripts
    let bundle = scripts::load_scripts_from_dir(&cli.scripts_dir)?;

    // simulation complète
    let output = runner::run(&bundle)?;

    // sauvegarde des frames (même en cas d'erreur)
    export::export_frames(&cli.out_dir, &output.frames)?;

    // en cas d'echec, on transmet l'erreur
    // pas de rapport final
    if let Some(error) = output.error {
        return Err(error.into());
    }

    // rapport de simulation
    let score = output.score.unwrap_or(serde_json::Value::Null);

    export::export_report(&cli.out_dir, &output.frames, score)?;

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Erreur : {}", error);
        std::process::exit(1);
    }
}
