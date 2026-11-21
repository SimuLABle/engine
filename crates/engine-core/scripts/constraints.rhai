
import "env" as env;

// Grille du monde
// Chaque nombre représente une case
let grid = [];

// Budget disponible pour le joueur
let budget = 0;

// Nombre de tours écoulés
let step_count = 0;


// init admin
fn setup() {

    grid = env::new_forest(15);

    grid[7] = env::FIRE;

    budget = 2;

    step_count = 0;
}

// api de lecture
fn on_query(name, args) {

    switch name {

        "grid" => {

            // tableau indépendant
            let snapshot = [];

            for cell in grid {
                snapshot.push(cell);
            }

            return snapshot;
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

        "cut" => {

            if budget <= 0 {
                throw "Budget épuisé !";
            }

            let idx = args;
            if idx < 0 || idx >= grid.len() {
                throw "Index hors limites";
            }

            if grid[idx] == env::TREE {
                grid[idx] = env::EMPTY;
                budget -= 1;
            }

            return true;
        },

        _ => {
            throw `Action interdite: ${name}`;
        }
    }
}


// évolution du monde
fn tick() {

    grid = env::propagate(grid);

    step_count += 1;
}

// condition de fin
fn is_finished() {
    let no_fire = !grid.contains(env::FIRE);
    let max_steps = step_count >= 10;
    return no_fire || max_steps;
}


// score
fn score() {

    let saved = 0;

    for cell in grid {

        if cell == env::TREE {
            saved += 1;
        }
    }

    return saved;
}


// rendu graphique
fn render(step) {

    let changes = [];

    let spacing = 55;

    let start_x = 120;
    let y = 260;

    for i in 0..grid.len() {

        let cell = grid[i];

        // détermination de la couleur
        let color = if cell == env::TREE {
            "#2ed573"
        } else if cell == env::FIRE {
            "#ff4757"
        } else {
            "#57606f"
        };

        if step == 0 {

            changes.push(#{

                id: `cell_${i}`,

                action: "create",

                type: "triangle",

                x: start_x + (i * spacing),
                y: y,

                fill: color,
                stroke: "#ffffff",

                rotation: 0
            });

        } else {

            changes.push(#{ 

                id: `cell_${i}`,

                action: "update",

                fill: color
            });

        }
    }

    return changes;
}