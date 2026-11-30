export const EMPTY = 0;
export const TREE = 1;
export const FIRE = 2;

fn new_forest(width, height) {
    let g = [];

    for y in 0..height {
        let row = [];

        for x in 0..width {
            row.push(global::TREE);
        }

        g.push(row);
    }

    return g;
}

fn propagate(grid) {
    let height = grid.len();
    let width = grid[0].len();

    let next = [];

    for y in 0..height {

        let row = [];

        for x in 0..width {

            let cell = grid[y][x];

            if cell == global::FIRE {
                row.push(global::EMPTY);
                continue;
            }

            if cell == global::TREE {

                let fire_near =
                    (x > 0 && grid[y][x - 1] == global::FIRE) ||
                    (x < width - 1 && grid[y][x + 1] == global::FIRE) ||
                    (y > 0 && grid[y - 1][x] == global::FIRE) ||
                    (y < height - 1 && grid[y + 1][x] == global::FIRE);

                if fire_near {
                    row.push(global::FIRE);
                } else {
                    row.push(global::TREE);
                }

                continue;
            }

            // une case vide reste vide
            row.push(global::EMPTY);
        }

        next.push(row);
    }

    return next;
}
