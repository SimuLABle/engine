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


    ()
}
