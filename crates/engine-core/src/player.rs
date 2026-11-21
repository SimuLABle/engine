// ============================================================
// PLAYER.RS
// ============================================================
//
// Responsabilités :
//
// - Créer le moteur du joueur
// - Configurer son sandbox
// - Importer l'API autorisée
// - Compiler init.rhai et update.rhai
// - Exécuter init() et update()
//

use rhai::{
    Dynamic,
    Engine,
    Map,
    Module,
    Scope,
};

use rhai::module_resolvers::StaticModuleResolver;

use std::error::Error;

use crate::compiler::{
    compile_script,
    assert_fn_exists,
};

use crate::scripts::ScriptBundle;

pub struct PlayerRuntime<'a> {

    // Moteur Rhai du joueur
    engine: Engine,

    // Scripts compilés
    init_ast: rhai::AST,
    update_ast: rhai::AST,

    // Mémoire d'exécution du joueur
    scope: Scope<'a>,

    // Mémoire privée du joueur
    state: Dynamic,
}


// ============================================================
// CRÉATION DU JOUEUR
// ============================================================

pub fn create_player(
    scripts: &ScriptBundle,
    api_module: Module,
) -> Result<PlayerRuntime<'static>, Box<dyn Error>> {

    // création d'un moteur indépendant
    let mut engine = Engine::new();
    engine.set_max_expr_depths(128, 128);
    engine.set_max_operations(50_000);

    // intégration module api
    let mut resolver = StaticModuleResolver::new();

    resolver.insert(
        "api",
        api_module,
    );

    engine.set_module_resolver(resolver);


    // création des scripts
    let init_ast = compile_script(
        &engine,
        &scripts.player_init,
    )?;

    let update_ast = compile_script(
        &engine,
        &scripts.player_update,
    )?;


    // validation
    assert_fn_exists(
        &init_ast,
        "init",
        1,
    )?;

    assert_fn_exists(
        &update_ast,
        "update",
        1,
    )?;


    // MÉMOIRE DU JOUEUR
    let scope = Scope::new();

    // Le joueur peut conserver des informations dans son "state",
    // c'est ce qui lui permet de creer ses propres variable et de les utiliser dans l'init et l'update
    //
    // ex Rhai :
    // state["last_position"] = 5;
    //
    // Cette mémoire est indépendante de l'état administratif
    let state = Dynamic::from(Map::new());


    Ok(PlayerRuntime {
        engine,
        init_ast,
        update_ast,
        scope,
        state,
    })
}


// ============================================================
// MÉTHODES DU JOUEUR
// ============================================================

impl PlayerRuntime<'_> {

    // INIT()
    // Appelée une seule fois avant le premier tour
    pub fn init(
        &mut self,
    ) -> Result<(), Box<dyn Error>> {

        self.engine.call_fn::<()>(
            &mut self.scope,
            &self.init_ast,
            "init",
            (self.state.clone(),),
        )?;

        Ok(())
    }


    // UPDATE()
    // Appelée à chaque step de simulation
    pub fn update(
        &mut self,
    ) -> Result<(), Box<dyn Error>> {

        self.engine.call_fn::<()>(
            &mut self.scope,
            &self.update_ast,
            "update",
            (self.state.clone(),),
        )?;

        Ok(())
    }
}
