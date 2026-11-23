import "api" as api;

fn find_fire(map) {

    for y in 0..map.len() {

        let x = map[y].index_of(2);

        if x != -1 {
            return #{ x: x, y: y };
        }
    }

    ()
}

fn update(state) {

    let budget = api::query("budget", ());

    if budget > 0 {

        let map = api::query("grid", ());

        let fire = find_fire(map);

        if fire != () {

            // on coupe l'arbre à droite du feu s'il existe
            if fire.x + 1 < map[0].len() {
                api::act("cut", #{ x: fire.x + 1, y: fire.y });
            }
        }
    }

    ()
}
