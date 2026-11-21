// ============================================================
// MAIN.RS
// ============================================================
//
// Point d'entrée du moteur
//
// Ce fichier orchestre simplement les différents modules
//

// déclaration des modules
use engine_core::{
    admin,
    api,
    export,
    player,
    scripts,
    simulation,
};

use std::cell::RefCell;
use std::rc::Rc;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // chargement des scripts
    let scripts = scripts::load_local_scripts()?;

    // création moteur admin
    let admin = Rc::new(RefCell::new(admin::create_admin(&scripts)?));

    // création api utilisateur
    let api_module = api::create_api_module(admin.clone());

    // creation du joueur
    let mut player = player::create_player(&scripts, api_module)?;

    // init du joueur
    player.init()?;

    // exécution de la simulation
    // simulation.rs empruntera admin uniquement quand nécessaire
    let (frames, sim_result) = simulation::run_simulation(admin.clone(), &mut player);

    // sauvegardes des frames (même en cas d'erreur)
    export::export_frames(&frames)?;

    // en cas d'echec, on transmet l'erreur
    // pas de rapport final
    sim_result?;

    // score de simulation
    let final_score = admin.borrow_mut().score()?;

    // rapport de simulation
    export::export_report(&frames, final_score)?;

    Ok(())
}
