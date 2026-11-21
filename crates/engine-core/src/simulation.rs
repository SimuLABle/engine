// ============================================================
// SIMULATION.RS
// ============================================================
//
// Exécute la simulation
//
// Connais uniquement les fonctions du contrat admin et du moteur joueur
//

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

use crate::admin::AdminRuntime;
use crate::player::PlayerRuntime;

use crate::models::FrameData;
use crate::renderer::parse_rhai_changes;

// Résultat d'une simulation
// On sauvegarde les frames même en cas d'erreur durant la simulation
pub fn run_simulation(
    admin: Rc<RefCell<AdminRuntime<'static>>>,
    player: &mut PlayerRuntime<'static>,
) -> (Vec<FrameData>, Result<(), Box<dyn Error>>) {
    let mut frames = Vec::new();

    let mut step = 0;

    let result: Result<(), Box<dyn Error>> = (|| {
        loop {
            
            // on demande à l'admi le changements graphiques
            let raw_changes = admin.borrow_mut().render(step as i64)?;

            // conversion en structures Rust
            let changes = parse_rhai_changes(raw_changes)?;

            // sauvegarde de la frame
            frames.push(FrameData {
                frame: step,
                changes,
            });

            // fin de simulation
            if admin.borrow_mut().is_finished()? {
                break;
            }

            // step joueur
            player.update()?;

            // step admin
            admin.borrow_mut().tick()?;

            step += 1;
        }

        Ok(())
    })();

    // on retourne les frames et le résultat
    // meme en cas d'erreur, les frames déjà produites ne sont pas perdues
    (frames, result)
}
