// ============================================================
// API.RS
// ============================================================
//
// Crée le module API accessible au joueur, il pourra écrire :
// 
// api::query("grid", ());
// api::act("cut", 5);
// 
// Mais ces fonctions seront exécutées en Rust
//
// Le joueur n'a JAMAIS accès directement au Scope admin
//

use rhai::{
    Dynamic,
    EvalAltResult,
    Module,
};

use std::cell::RefCell;
use std::rc::Rc;

use crate::admin::AdminRuntime;

pub fn create_api_module(
    admin: Rc<RefCell<AdminRuntime<'static>>>,
) -> Module {

    let mut module = Module::new();

    // QUERY()
    let admin_query = admin.clone();

    module.set_native_fn(

        "query",

        move |name: &str, args: Dynamic|
            -> Result<Dynamic, Box<EvalAltResult>> {

            // on récupère temporairement l'accès mutable au moteur administratif
            let mut admin = admin_query.borrow_mut();

            // On délègue le travail à AdminRuntime
            admin.query(
                name.to_string(),
                args,
            )
        }
    );


    // ACT()
    let admin_action = admin.clone();

    module.set_native_fn(

        "act",

        move |name: &str, args: Dynamic|
            -> Result<Dynamic, Box<EvalAltResult>> {

            let mut admin = admin_action.borrow_mut();

            admin.act(
                name.to_string(),
                args,
            )
        }
    );

    // le module est maintenant prêt à être importé dans init.rhai et update.rhai
    module
}
