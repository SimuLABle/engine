// ============================================================
// RENDERER.RS
// ============================================================
//
// Converti le résultat de render(step) en SceneEntity
//
// Le script Rhai décrit la scène COMPLÈTE
// Nous on se soucie pas de ce qui a changé et c'est diff.rs qui le calcule
//

use rhai::{Dynamic, Map};

use std::collections::HashSet;
use std::error::Error;

use crate::models::SceneEntity;

// formes connues du GUI
const VALID_TYPES: [&str; 4] = ["square", "circle", "triangle", "arrow"];

// Rhai peut retourner un i64 ou un f64
// Notre modèle graphique utilise des f64
fn optional_number(map: &Map, key: &str, id: &str) -> Result<Option<f64>, Box<dyn Error>> {
    match map.get(key) {
        None => Ok(None),

        Some(value) => {
            let number = value
                .as_float()
                .ok()
                .or_else(|| value.as_int().ok().map(|i| i as f64));

            match number {
                Some(n) => Ok(Some(n)),
                None => Err(format!("Entité `{}` : `{}` doit être un nombre", id, key).into()),
            }
        }
    }
}

fn required_number(map: &Map, key: &str, id: &str) -> Result<f64, Box<dyn Error>> {
    optional_number(map, key, id)?
        .ok_or_else(|| format!("Entité `{}` : champ `{}` manquant", id, key).into())
}

fn optional_string(
    map: &Map,
    key: &str,
    id: &str,
    default: &str,
) -> Result<String, Box<dyn Error>> {
    match map.get(key) {
        None => Ok(default.to_string()),

        Some(value) => value
            .clone()
            .into_string()
            .map_err(|found| -> Box<dyn Error> {
                format!(
                    "Entité `{}` : `{}` doit être une chaîne (reçu {})",
                    id, key, found
                )
                .into()
            }),
    }
}

// Conversion du tableau Rhai en Vec<SceneEntity>
pub fn parse_scene(raw: Dynamic) -> Result<Vec<SceneEntity>, Box<dyn Error>> {
    let array = raw
        .into_array()
        .map_err(|_| "render(step) doit retourner un tableau")?;

    let mut entities = Vec::with_capacity(array.len());
    let mut seen_ids = HashSet::new();

    for item in array {
        // chaque élément doit être une Map
        let map: Map = item
            .try_cast::<Map>()
            .ok_or("Un élément graphique doit être une Map")?;

        // identifiant unique
        let id = map
            .get("id")
            .ok_or("Un élément graphique n'a pas de champ id")?
            .to_string();

        if !seen_ids.insert(id.clone()) {
            return Err(format!("Identifiant d'entité en double : `{}`", id).into());
        }

        // forme
        let r#type = optional_string(&map, "type", &id, "square")?;

        if !VALID_TYPES.contains(&r#type.as_str()) {
            return Err(format!(
                "Entité `{}` : type `{}` inconnu (attendu : {})",
                id,
                r#type,
                VALID_TYPES.join(", ")
            )
            .into());
        }

        entities.push(SceneEntity {
            r#type,

            x: required_number(&map, "x", &id)?,

            y: required_number(&map, "y", &id)?,

            fill: optional_string(&map, "fill", &id, "#000000")?,

            stroke: optional_string(&map, "stroke", &id, "#FFFFFF")?,

            rotation: optional_number(&map, "rotation", &id)?.unwrap_or(0.0),

            id,
        });
    }

    Ok(entities)
}
