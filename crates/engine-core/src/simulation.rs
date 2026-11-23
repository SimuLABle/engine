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

use crate::diff::SceneTracker;
use crate::models::FrameData;
use crate::renderer::parse_scene;

// plafond de sécurité : empêche une simulation qui ne se termine jamais
const MAX_STEPS: usize = 10_000;

// Résultat d'une simulation
// On sauvegarde les frames même en cas d'erreur durant la simulation
pub fn run_simulation(
    admin: Rc<RefCell<AdminRuntime<'static>>>,
    player: &mut PlayerRuntime<'static>,
) -> (Vec<FrameData>, Result<(), Box<dyn Error>>) {
    let mut frames = Vec::new();

    // mémorise la scène précédente pour ne produire que les changements
    let mut tracker = SceneTracker::new();

    let mut step = 0;

    let result: Result<(), Box<dyn Error>> = (|| {
        loop {

            if step >= MAX_STEPS {
                return Err(format!(
                    "Simulation interrompue : plus de {} steps",
                    MAX_STEPS
                ).into());
            }

            // on demande à l'admin la scène complète
            let raw_scene = admin.borrow_mut().render(step as i64)?;

            // conversion en structures Rust
            let scene = parse_scene(raw_scene)?;

            // le moteur calcule seul les create / update / delete
            let changes = tracker.diff(scene);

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
