// ============================================================
// LIMITS.RS
// ============================================================
//
// Limites communes aux moteurs Rhai (admin et joueur)
//

use rhai::Engine;

pub fn apply_limits(engine: &mut Engine, max_operations: u64) {
    // profondeur d'expressions et d'appels
    engine.set_max_expr_depths(128, 128);
    engine.set_max_call_levels(64);

    // taille des données
    engine.set_max_string_size(100_000);
    engine.set_max_array_size(100_000);
    engine.set_max_map_size(10_000);

    // nombre d'opérations par appel de fonction
    engine.set_max_operations(max_operations);
}
