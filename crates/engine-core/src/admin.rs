// ============================================================
// ADMIN.RS
// ============================================================
//
// Le moteur administratif
//
// Il possède son Engine et Scope en plus de l'AST des contraintes
//

use rhai::{
    Dynamic,
    Engine,
    EvalAltResult,
    Module,
    Scope,
};

use rhai::module_resolvers::StaticModuleResolver;

use std::error::Error;

use crate::compiler::{
    compile_script,
    assert_fn_exists,
};

use crate::limits::apply_limits;
use crate::scripts::ScriptBundle;

pub struct AdminRuntime<'a> {

    // moteur Rhai administratif
    pub engine: Engine,

    // code compilé des contraintes
    pub ast: rhai::AST,

    // mémoire d'exécution administrative
    pub scope: Scope<'a>,
}

pub fn create_admin(
    scripts: &ScriptBundle,
) -> Result<AdminRuntime<'static>, Box<dyn Error>> {

    // création du moteur
    let mut engine = Engine::new();
    apply_limits(&mut engine, 1_000_000);

    // création de l'env
    let env_ast = compile_script(
        &engine,
        &scripts.environment,
    )?;

    // transformation de env.rhai en module
    // les fonctions et constantes exportées sont transmises à constraints.rhai
    let env_module = Module::eval_ast_as_new(
        Scope::new(),
        &env_ast,
        &engine,
    )?;

    // enregistrement du module env
    let mut resolver = StaticModuleResolver::new();

    resolver.insert(
        "env",
        env_module,
    );

    engine.set_module_resolver(resolver);

    // compilation des contraintes
    let constraints_source = scripts
        .constraints
        .as_ref()
        .ok_or("Les contraintes sont absentes en mode challenge")?;

    let ast = compile_script(
        &engine,
        constraints_source,
    )?;

    // vérification du contrat administratif
    assert_fn_exists(&ast, "setup", 0)?;
    assert_fn_exists(&ast, "on_query", 2)?;
    assert_fn_exists(&ast, "on_action", 2)?;
    assert_fn_exists(&ast, "tick", 0)?;
    assert_fn_exists(&ast, "is_finished", 0)?;
    assert_fn_exists(&ast, "render", 1)?;
    assert_fn_exists(&ast, "score", 0)?;

    // création du scope
    let mut scope = Scope::new();

    // déclarations globales du script
    engine.run_ast_with_scope(
        &mut scope,
        &ast,
    )?;

    // init de la simulation
    engine.call_fn::<()>(
        &mut scope,
        &ast,
        "setup",
        (),
    )?;

    Ok(AdminRuntime {
        engine,
        ast,
        scope,
    })
}


// ============================================================
// MÉTHODES DE ADMINRUNTIME
// ============================================================
//
// Ces méthodes permettent aux autres modules Rust d'utiliser les fonctions administratives
//
// On centralise ici tous les appels vers constraints.rhai
//

impl AdminRuntime<'_> {

    // INTERROGER L'ENVIRONNEMENT
    pub fn query(
        &mut self,
        name: String,
        args: Dynamic,
    ) -> Result<Dynamic, Box<EvalAltResult>> {

        self.engine.call_fn(
            &mut self.scope,
            &self.ast,
            "on_query",
            (name, args),
        )
    }

    // EFFECTUER UNE ACTION
    pub fn act(
        &mut self,
        name: String,
        args: Dynamic,
    ) -> Result<Dynamic, Box<EvalAltResult>> {

        self.engine.call_fn(
            &mut self.scope,
            &self.ast,
            "on_action",
            (name, args),
        )
    }

    // FAIRE ÉVOLUER LE MONDE
    pub fn tick(
        &mut self,
    ) -> Result<(), Box<EvalAltResult>> {

        self.engine.call_fn::<()>(
            &mut self.scope,
            &self.ast,
            "tick",
            (),
        )
    }

    // VÉRIFIER LA FIN DE LA SIMULATION
    pub fn is_finished(
        &mut self,
    ) -> Result<bool, Box<EvalAltResult>> {

        self.engine.call_fn::<bool>(
            &mut self.scope,
            &self.ast,
            "is_finished",
            (),
        )
    }

    // GÉNÉRER LES INSTRUCTIONS GRAPHIQUES
    pub fn render(
        &mut self,
        step: i64,
    ) -> Result<Dynamic, Box<EvalAltResult>> {

        self.engine.call_fn(
            &mut self.scope,
            &self.ast,
            "render",
            (step,),
        )
    }

    // CALCULER LE SCORE
    pub fn score(
        &mut self,
    ) -> Result<Dynamic, Box<EvalAltResult>> {

        self.engine.call_fn(
            &mut self.scope,
            &self.ast,
            "score",
            (),
        )
    }
}
