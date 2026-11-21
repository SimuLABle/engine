import "api" as api;

fn init(state) {

    let map = api::query("grid", ());

    let fire_idx = map.index_of(2);

    if fire_idx != -1 && fire_idx >= 1 {

        api::act("cut", fire_idx - 1);

    }

    ()
}
