// ============================================================
// SCRIPTS.RS
// ============================================================
//
// Ce module est réponsable de récupérer les sources Rhai, il ne compile PAS les scripts
//
// Contient toutes les sources nécessaires à une simulation
//
// Le reste du moteur ne doit pas connaître la provenance des scripts
//

use std::error::Error;
use std::fs;

pub struct ScriptBundle {
    pub environment: String,
    pub constraints: Option<String>,
    pub player_init: String,
    pub player_update: String,
}

const PROJECT_FOLDER_NAME: &str = "robot";

// charge les scripts depuis le disque
pub fn load_local_scripts() -> Result<ScriptBundle, Box<dyn Error>> {
    let environment = fs::read_to_string(format!("scripts/{}/env.rhai", PROJECT_FOLDER_NAME))?;

    let constraints =
        fs::read_to_string(format!("scripts/{}/constraints.rhai", PROJECT_FOLDER_NAME))?;

    let player_init = fs::read_to_string(format!("scripts/{}/init.rhai", PROJECT_FOLDER_NAME))?;

    let player_update = fs::read_to_string(format!("scripts/{}/update.rhai", PROJECT_FOLDER_NAME))?;

    Ok(ScriptBundle {
        environment,
        constraints: Some(constraints),
        player_init,
        player_update,
    })
}
