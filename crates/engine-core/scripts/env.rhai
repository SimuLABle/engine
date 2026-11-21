export const EMPTY = 0;
export const TREE = 1;
export const FIRE = 2;

fn new_forest(size) {
    let g = [];

    for i in 0..size {
        g.push(global::TREE);
    }

    return g;
}

fn propagate(grid) {
    let next = [];

    for i in 0..grid.len() {

        let cell = grid[i];

        if cell == global::FIRE {
            next.push(global::EMPTY);

            continue;
        }

        if cell == global::TREE {

            let left_fire =
                i > 0 &&
                grid[i - 1] == global::FIRE;

            let right_fire =
                i < grid.len() - 1 &&
                grid[i + 1] == global::FIRE;

            if left_fire || right_fire {
                next.push(global::FIRE);
            } else {
                next.push(global::TREE);
            }

            continue;
        }
        
        // une case vide reste vide
        next.push(global::EMPTY);

    }

    // on retourne la nouvelle grille
    return next;
}
