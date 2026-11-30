import "api" as api;

fn clear_path() {
    // on tente d'aller en avant
    let moved = api::act("forward", ());

    // si on a pas bougé, alors on tente de detruire l'obstacle
    if !moved {
        api::act("destroy", ());
        api::act("forward", ());
    }
}

fn update(state) {
    // on récupère notre position
    state["robot"] = api::query("robot", ());

    // on tente toujours d'avancer
    clear_path();

    // si on a toujours pas bougé, alors nous sommes en bordure
    let pos = api::query("robot", ());
    if state["robot"].x == pos.x && state["robot"].y == pos.y {
        if pos.direction == 3 {
            api::act("turn_left", ());
            clear_path();
            api::act("turn_left", ());
        }
        else if pos.direction == 1 {
            api::act("turn_right", ());
            clear_path();
            api::act("turn_right", ());
        }
    }

    ()
}
