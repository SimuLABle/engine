
import "env" as env;

let grid = [];
let budget = 0;
let step_count = 0;

// init admin
fn setup() {

    grid = env::new_forest(9, 9);
    
    grid[4][4] = env::FIRE;

    budget = 4;

    step_count = 0;

}

// api de lecture
fn on_query(name, args) {

    switch name {

        "grid" => {

            let snapshot = [];

            for row in grid {
                let row_copy = [];

                for cell in row {
                    row_copy.push(cell);
                }

                snapshot.push(row_copy);
            }

            return snapshot;
        },

        "width" => {
            return grid[0].len();
        },

        "height" => {
            return grid.len();
        },

        "budget" => {
            return budget;
        },

        "step_count" => {
            return step_count;
        },

        _ => {
            throw `Query inconnue: ${name}`;
        }
    }
}

// api d'action
fn on_action(name, args) {

    switch name {

        // api::act("cut", #{ x: 3, y: 4 })
        "cut" => {

            if budget <= 0 {
                throw "Budget épuisé !";
            }

            let x = args["x"];
            let y = args["y"];

            if x < 0 || x >= grid[0].len() ||
               y < 0 || y >= grid.len() {
                throw "Coordonnées hors limites";
            }

            if grid[y][x] == env::TREE {
                grid[y][x] = env::EMPTY;
                budget -= 1;
            }

            return true;
        },

        _ => {
            throw `Action interdite: ${name}`;
        }
    }
}

fn tick() {

    grid = env::propagate(grid);

    step_count += 1;
}

// condition de fin
fn is_finished() {

    let no_fire = true;

    for row in grid {
        if row.contains(env::FIRE) {
            no_fire = false;
            break;
        }
    }

    let max_steps = step_count >= 20;

    return no_fire || max_steps;
}


// score
fn score() {

    let saved = 0;

    for row in grid {
        for cell in row {
            if cell == env::TREE {
                saved += 1;
            }
        }
    }

    return saved;
}


// rendu graphique
//
// On décrit la scène COMPLÈTE : une Map par entité visible.
// Le moteur compare tout seul avec la frame précédente.
//
// Champs : id, x, y (obligatoires)
//          type, fill, stroke, rotation (optionnels)
fn render(step) {

    let entities = [];

    let spacing = 40;

    let start_x = 120;
    let start_y = 80;

    for y in 0..grid.len() {

        for x in 0..grid[0].len() {

            let cell = grid[y][x];

            // détermination de la couleur
            let color = if cell == env::TREE {
                "#2ed573"
            } else if cell == env::FIRE {
                "#ff4757"
            } else {
                "#57606f"
            };

            entities.push(#{
                id: `cell_${x}_${y}`,
                type: "square",
                x: start_x + (x * spacing),
                y: start_y + (y * spacing),
                fill: color,
                stroke: "#ffffff"
            });
        }
    }

    return entities;
}
