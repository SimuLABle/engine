// ============================================================
// COMPILER.RS
// ============================================================
//
// Responsabilités :
//
// - Compiler les scripts Rhai
// - Vérifier les fonctions obligatoires
//
// Ne lance pas les simulations
//

use rhai::{AST, Engine};
use std::error::Error;

// Compile un texte Rhai
// Plus tard, cette fonction récupèrera le script depuis le backend principal
pub fn compile_script(
    engine: &Engine,
    source: &str,
) -> Result<AST, Box<dyn Error>> {

    let ast = engine.compile(source)?;

    Ok(ast)
}

// Vérifie qu'une fonction existe dans un AST
//
// ex :
// assert_fn_exists(&ast, "update", 1);
//
// Vérifie que update possède un paramètre
//
// TODO : vérifier les types de paramètres et le type de retour
pub fn assert_fn_exists(
    ast: &AST,
    fn_name: &str,
    params_count: usize,
) -> Result<(), String> {

    let exists = ast
        .iter_functions()
        .any(|f| {
            f.name == fn_name
                && f.params.len() == params_count
        });

    if !exists {

        return Err(format!(
            "Contrat non respecté : la fonction `{}` ({} arguments) est manquante.",
            fn_name,
            params_count
        ));

    }

    Ok(())
}
