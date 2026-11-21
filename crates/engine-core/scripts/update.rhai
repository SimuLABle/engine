import "api" as api;

fn update(state) {

    let budget = api::query("budget", ());

    if budget > 0 {

        let map = api::query("grid", ());

        let fire_idx = map.index_of(2);

        if fire_idx != -1 && fire_idx + 1 < map.len() {

            api::act("cut", fire_idx + 1);

        }
    }

    ()
}
