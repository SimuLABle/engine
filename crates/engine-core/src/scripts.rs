// ============================================================
// SCRIPTS.RS
// ============================================================
//
// Ce module est réponsable de récupérer les sources Rhai, il ne compile PAS les scripts
//
// Contient toutes les sources nécessaires à une simulation
//
// Le reste du moteur ne doit pas connaître la provenance des scripts
// (dossier, requête HTTP, base de données...)
//

use std::error::Error;
use std::fs;
use std::path::Path;

pub struct ScriptBundle {
    pub environment: String,
    pub constraints: Option<String>,
    pub player_init: String,
    pub player_update: String,
}

// charge les scripts depuis un dossier contenant :
// env.rhai, constraints.rhai, init.rhai, update.rhai
pub fn load_scripts_from_dir(dir: &Path) -> Result<ScriptBundle, Box<dyn Error>> {

    if !dir.is_dir() {
        return Err(format!(
            "Dossier de scripts introuvable : {}",
            dir.display()
        ).into());
    }

    let read = |name: &str| -> Result<String, String> {

        let path = dir.join(name);

        fs::read_to_string(&path).map_err(|e| {
            format!("Impossible de lire {} : {}", path.display(), e)
        })
    };

    Ok(ScriptBundle {
        environment: read("env.rhai")?,
        constraints: Some(read("constraints.rhai")?),
        player_init: read("init.rhai")?,
        player_update: read("update.rhai")?,
    })
}
