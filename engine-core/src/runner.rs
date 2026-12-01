// ============================================================
// RUNNER.RS
// ============================================================
//
// Orchestre une simulation complète à partir d'un ScriptBundle
//

use serde::Serialize;

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

use crate::models::FrameData;
use crate::scripts::ScriptBundle;
use crate::{admin, api, player, simulation};

#[derive(Serialize)]
pub struct SimulationOutput {
    // frames produites (même en cas d'erreur d'exécution)
    pub frames: Vec<FrameData>,

    // score final (absent si la simulation a échoué)
    pub score: Option<serde_json::Value>,

    // erreur survenue pendant la simulation
    pub error: Option<String>,
}

// Erreurs de compilation, de contrat, de setup() ou d'init() : Err
// Erreur pendant la simulation : Ok avec `error`, les frames sont conservées
pub fn run(bundle: &ScriptBundle) -> Result<SimulationOutput, Box<dyn Error>> {
    // moteur admin
    let admin = Rc::new(RefCell::new(admin::create_admin(bundle)?));

    // api utilisateur
    let api_module = api::create_api_module(admin.clone());

    // joueur
    let mut player = player::create_player(bundle, api_module)?;

    player.init()?;

    // simulation
    let (frames, sim_result) = simulation::run_simulation(admin.clone(), &mut player);

    if let Err(error) = sim_result {
        return Ok(SimulationOutput {
            frames,
            score: None,
            error: Some(error.to_string()),
        });
    }

    // score final : Dynamic Rhai -> JSON
    let score = admin.borrow_mut().score()?;
    let score: serde_json::Value = rhai::serde::from_dynamic(&score)?;

    Ok(SimulationOutput {
        frames,
        score: Some(score),
        error: None,
    })
}
