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

// charge les scripts depuis le disque
pub fn load_local_scripts() -> Result<ScriptBundle, Box<dyn Error>> {

    let environment = fs::read_to_string(
        "scripts/env.rhai"
    )?;

    let constraints = fs::read_to_string(
        "scripts/constraints.rhai"
    )?;

    let player_init = fs::read_to_string(
        "scripts/init.rhai"
    )?;

    let player_update = fs::read_to_string(
        "scripts/update.rhai"
    )?;

    Ok(ScriptBundle {
        environment,
        constraints: Some(constraints),
        player_init,
        player_update,
    })
}
