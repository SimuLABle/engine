import "env" as env;

let grid = [];
let robot_x = 1;
let robot_y = 1;
let direction = 1;
let step_count = 0;
let destroyed_count = 0;

fn setup() {
    grid = env::new_world(9,9);

    robot_x = 1;
    robot_y = 1;
    direction = 1;
    step_count = 0;
    destroyed_count = 0;
}

// Lecture de l'état.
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
        "robot" => {
            return #{
                x: robot_x,
                y: robot_y,
                direction: direction
            };
        },
        "step_count" => {
            return step_count;
        },
        "destroyed_count" => {
            return destroyed_count;
        },
        _ => {
            throw `Query inconnue: ${name}`;
        }
    }
}

// Calcule la case située devant ou derrière le robot.
fn target_position(x, y, dir, forward) {
    let dx = 0;
    let dy = 0;

    if dir == 0 {
        dy = -1;
    } else if dir == 1 {
        dx = 1;
    } else if dir == 2 {
        dy = 1;
    } else {
        dx = -1;
    }

    if !forward {
        dx = -dx;
        dy = -dy;
    }

    return #{
        x: x + dx,
        y: y + dy
    };
}

// Actions autorisées.
fn on_action(name, args) {
    switch name {
        "turn_left" => {
            direction = (direction + 3) % 4;
            return true;
        },

        "turn_right" => {
            direction = (direction + 1) % 4;
            return true;
        },

        "forward" => {
            let target = target_position(robot_x, robot_y, direction, true);

            if target.x < 0 || target.x >= grid[0].len() ||
               target.y < 0 || target.y >= grid.len() {
                return false;
            }

            if grid[target.y][target.x] == env::BLOCK {
                return false;
            }

            robot_x = target.x;
            robot_y = target.y;
            return true;
        },

        "backward" => {
            let target = target_position(robot_x, robot_y, direction, false);

            if target.x < 0 || target.x >= grid[0].len() ||
               target.y < 0 || target.y >= grid.len() {
                return false;
            }

            if grid[target.y][target.x] == env::BLOCK {
                return false;
            }

            robot_x = target.x;
            robot_y = target.y;
            return true;
        },

        "destroy" => {
            let target = target_position(robot_x, robot_y, direction, true);

            if target.x < 0 || target.x >= grid[0].len() ||
               target.y < 0 || target.y >= grid.len() {
                return false;
            }

            if grid[target.y][target.x] == env::BLOCK {
                grid[target.y][target.x] = env::EMPTY;
                destroyed_count += 1;
            }

            return true;
        },

        _ => {
            throw `Action interdite: ${name}`;
        }
    }
}

// Le monde ne change pas tout seul.
fn tick() {
    step_count += 1;
}

fn is_finished() {
    let blocks_cleared = true;

    for row in grid {
        if row.contains(env::BLOCK) {
            blocks_cleared = false;
        }
    }

    return blocks_cleared || step_count >= 50;
}

fn score() {
    return destroyed_count;
}

// Rendu de la scène.
fn render(step) {
    let entities = [];
    let spacing = 40;
    let start_x = 120;
    let start_y = 80;

    // Blocs.
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == env::BLOCK {
                entities.push(#{
                    id: `block_${x}_${y}`,
                    type: "square",
                    x: start_x + (x * spacing),
                    y: start_y + (y * spacing),
                    fill: "#8b8b8b",
                    stroke: "#ffffff"
                });
            }
        }
    }

    // Robot : la rotation indique son orientation.
    let angle = direction * 90;

    entities.push(#{
        id: "robot",
        type: "circle",
        x: start_x + (robot_x * spacing),
        y: start_y + (robot_y * spacing),
        fill: "#3498db",
        stroke: "#ffffff",
        rotation: angle
    });

    return entities;
}
