// ============================================================
// DIFF.RS
// ============================================================
//
// Calcule les changements graphiques entre deux scènes
//
// Les scripts Rhai décrivent la scène complète à chaque step
// Ce module ne garde que ce qui a changé et produit :
//
//   create : to (état complet)
//   update : from + to (uniquement les champs modifiés)
//   delete : from (état complet, pour pouvoir restaurer)
//

use std::collections::HashMap;

use crate::models::{EntityProps, FrameChange, SceneEntity};

// Mémorise la scène de la frame précédente
pub struct SceneTracker {
    // entités de la frame précédente
    previous: HashMap<String, SceneEntity>,

    // leur ordre, pour que les delete soient déterministes
    previous_order: Vec<String>,
}

impl SceneTracker {
    pub fn new() -> Self {
        SceneTracker {
            previous: HashMap::new(),
            previous_order: Vec::new(),
        }
    }

    // compare la scène souhaitée à la précédente
    // renvoie les changements et mémorise la nouvelle scène
    pub fn diff(&mut self, desired: Vec<SceneEntity>) -> Vec<FrameChange> {
        let mut changes = Vec::new();

        let mut next = HashMap::with_capacity(desired.len());
        let mut next_order = Vec::with_capacity(desired.len());

        for entity in desired {
            match self.previous.get(&entity.id) {
                // nouvelle entité
                None => changes.push(FrameChange {
                    id: entity.id.clone(),
                    action: "create".to_string(),
                    from: None,
                    to: Some(full_props(&entity)),
                }),

                // entité existante : on ne garde que les champs modifiés
                Some(old) => {
                    if let Some(change) = update_change(old, &entity) {
                        changes.push(change);
                    }
                }
            }

            next_order.push(entity.id.clone());
            next.insert(entity.id.clone(), entity);
        }

        // entités qui ont disparu de la scène
        for id in &self.previous_order {
            if !next.contains_key(id) {
                let old = &self.previous[id];

                changes.push(FrameChange {
                    id: id.clone(),
                    action: "delete".to_string(),
                    from: Some(full_props(old)),
                    to: None,
                });
            }
        }

        self.previous = next;
        self.previous_order = next_order;

        changes
    }
}
impl Default for SceneTracker {
    fn default() -> Self {
        Self::new()
    }
}

// toutes les propriétés d'une entité
fn full_props(entity: &SceneEntity) -> EntityProps {
    EntityProps {
        r#type: Some(entity.r#type.clone()),
        x: Some(entity.x),
        y: Some(entity.y),
        fill: Some(entity.fill.clone()),
        stroke: Some(entity.stroke.clone()),
        rotation: Some(entity.rotation),
    }
}

// remplit from / to si le champ a changé
macro_rules! diff_field {
    ($old:expr, $new:expr, $from:expr, $to:expr, $changed:expr, $field:ident) => {
        if $old.$field != $new.$field {
            $from.$field = Some($old.$field.clone());
            $to.$field = Some($new.$field.clone());
            $changed = true;
        }
    };
}

// None si l'entité n'a pas changé
fn update_change(old: &SceneEntity, new: &SceneEntity) -> Option<FrameChange> {
    let mut from = EntityProps::default();
    let mut to = EntityProps::default();
    let mut changed = false;

    diff_field!(old, new, from, to, changed, r#type);
    diff_field!(old, new, from, to, changed, x);
    diff_field!(old, new, from, to, changed, y);
    diff_field!(old, new, from, to, changed, fill);
    diff_field!(old, new, from, to, changed, stroke);
    diff_field!(old, new, from, to, changed, rotation);

    if !changed {
        return None;
    }

    Some(FrameChange {
        id: new.id.clone(),
        action: "update".to_string(),
        from: Some(from),
        to: Some(to),
    })
}
