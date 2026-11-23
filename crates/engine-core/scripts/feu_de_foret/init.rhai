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

fn init(state) {

    let map = api::query("grid", ());

    let fire = find_fire(map);

    if fire != () {

        // on coupe les 4 voisins du feu
        api::act("cut", #{ x: fire.x - 1, y: fire.y });
        api::act("cut", #{ x: fire.x + 1, y: fire.y });
        api::act("cut", #{ x: fire.x, y: fire.y - 1 });
        api::act("cut", #{ x: fire.x, y: fire.y + 1 });
    }

    ()
}
