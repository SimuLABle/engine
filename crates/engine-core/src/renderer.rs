// ============================================================
// RENDERER.RS
// ============================================================
//
// Converti le résultat de render(step) en données Rust
// Il prépare juste les données destinées à PixiJS
//

use rhai::{
    Dynamic,
    Map,
};

use std::error::Error;

use crate::models::FrameChange;

// Extraction d'un nombre Rhai
// Rhai peut retourner un i64 ou un f64
// Notre modèle graphique utilise des f64
fn extract_number(
    map: &Map,
    key: &str,
) -> Option<f64> {

    map.get(key).and_then(|value| {

        value.as_float()
            .ok()
            .or_else(|| {
                value.as_int()
                    .ok()
                    .map(|i| i as f64)
            })

    })
}


// Conversion du tableau Rhai en Vec<FrameChange>
pub fn parse_rhai_changes(
    raw: Dynamic,
) -> Result<Vec<FrameChange>, Box<dyn Error>> {

    let array = raw
        .into_array()
        .map_err(|_| {
            "render(step) doit retourner un tableau"
        })?;


    let mut changes = Vec::new();


    for item in array {

        // chaque élément doit être une Map
        let map: Map = item
            .try_cast::<Map>()
            .ok_or(
                "Un élément graphique doit être une Map"
            )?;


        // champs obligatoires
        let id = map
            .get("id")
            .ok_or("Champ id manquant")?
            .to_string();

        let action = map
            .get("action")
            .ok_or("Champ action manquant")?
            .to_string();


        // construction de la structure Rust
        changes.push(FrameChange {

            id,

            action,

            r#type: map
                .get("type")
                .map(|v| v.to_string()),

            x: extract_number(&map, "x"),

            y: extract_number(&map, "y"),

            fill: map
                .get("fill")
                .map(|v| v.to_string()),

            stroke: map
                .get("stroke")
                .map(|v| v.to_string()),

            rotation: extract_number(&map, "rotation"),
        });
    }


    Ok(changes)
}
