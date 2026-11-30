export const EMPTY = 0;
export const BLOCK = 1;

// Grille 2D : grid[y][x]. Les blocs sont destructibles.
fn new_world(width, height) {
    let grid = [];

    for y in 0..height {
        let row = [];
        for x in 0..width {
            row.push(global::EMPTY);
        }
        grid.push(row);
    }

    // Quelques blocs pour créer un petit parcours.
    grid[1][2] = global::BLOCK;
    grid[2][1] = global::BLOCK;
    grid[2][3] = global::BLOCK;
    grid[2][4] = global::BLOCK;
    grid[3][4] = global::BLOCK;
    grid[5][2] = global::BLOCK;
    grid[5][3] = global::BLOCK;
    grid[6][6] = global::BLOCK;
    grid[7][6] = global::BLOCK;

    return grid;
}
