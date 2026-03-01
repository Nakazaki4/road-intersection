use std::time::{Duration, Instant};

use rand::Rng;
use sdl2::pixels::Color;

pub const WINDOW_WIDTH: i32 = 900;
pub const WINDOW_HEIGHT: i32 = 900;
pub const CAR_WIDTH: i32 = 35;
pub const CAR_HEIGHT: i32 = 35;
const SAFETY_GAP: i32 = 10;
const LANE_LENGTH: i32 = (WINDOW_WIDTH / 2) - 35;

const STOP_LINES: (i32, i32, i32, i32) = (415, 415, 485, 485);
const CAR_SPEED: i32 = 2;

// first we define the enums
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum LightState {
    Red,
    Green,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(PartialEq, Eq)]
pub enum Route {
    Straight,
    Left,
    Right,
}

// structs
#[derive(PartialEq, Eq)]
pub struct Car {
    pub x: i32,
    pub y: i32,
    origin: Direction,
    route: Route,
    has_turned: bool,
}

impl Car {
    pub fn new(direction: Direction) -> Self {
        let mut rng = rand::thread_rng();
        let route = match rng.gen_range(0..3) {
            0 => Route::Left,
            1 => Route::Straight,
            2 => Route::Right,
            _ => panic!(),
        };

        let (x, y) = match direction {
            Direction::West => (0, 450),
            Direction::North => (415, 0),
            Direction::East => (WINDOW_WIDTH, 415),
            Direction::South => (450, WINDOW_HEIGHT),
        };

        Car {
            x: x,
            y: y,
            origin: direction,
            route: route,
            has_turned: false,
        }
    }

    pub fn get_color(&self) -> Color {
        match self.route {
            Route::Left => Color::RGB(128, 0, 128),       // Purple
            Route::Straight => Color::RGB(255, 255, 255), // White
            Route::Right => Color::RGB(255, 165, 0),      // Orange
        }
    }
}

pub struct TrafficLight {
    pub state: LightState,
    timer: Instant,
    green_duration: Duration,
}

pub struct IntersectionState {
    pub cars: Vec<Car>,
    pub active_route: Direction,
    pub lights: [TrafficLight; 4],
    time_extended: bool,
}

impl IntersectionState {
    pub fn new() -> Self {
        let default_green = Duration::from_secs(5);
        let now = Instant::now();
        IntersectionState {
            cars: Vec::new(),
            active_route: Direction::West,
            lights: [
                TrafficLight {
                    state: LightState::Green,
                    timer: now,
                    green_duration: default_green,
                }, // W
                TrafficLight {
                    state: LightState::Red,
                    timer: now,
                    green_duration: default_green,
                }, // N
                TrafficLight {
                    state: LightState::Red,
                    timer: now,
                    green_duration: default_green,
                }, // E
                TrafficLight {
                    state: LightState::Red,
                    timer: now,
                    green_duration: default_green,
                }, // S
            ],
            time_extended: false,
        }
    }

    pub fn update_lights(&mut self) {
        let capacity = (LANE_LENGTH / (CAR_WIDTH + SAFETY_GAP)) as usize;

        let queue_volume = self
            .cars
            .iter()
            .filter(|c| c.origin == self.active_route)
            .count();

        let active_light_idx = match self.active_route {
            Direction::West => 0,
            Direction::North => 1,
            Direction::East => 2,
            Direction::South => 3,
        };

        if queue_volume >= capacity && !self.time_extended {
            self.lights[active_light_idx].green_duration += Duration::from_secs(2);
            self.time_extended = true;
            println!(
                "EXTEND{:?} {} {}",
                self.lights[active_light_idx].green_duration, queue_volume, capacity
            );
        }

        let elapsed = self.lights[active_light_idx].timer.elapsed();
        let duration = self.lights[active_light_idx].green_duration;

        if elapsed >= duration {
            self.lights[active_light_idx].state = LightState::Red;
            self.active_route = match self.active_route {
                Direction::West => Direction::North,
                Direction::North => Direction::East,
                Direction::East => Direction::South,
                Direction::South => Direction::West,
            };

            let new_idx = match self.active_route {
                Direction::West => 0,
                Direction::North => 1,
                Direction::East => 2,
                Direction::South => 3,
            };

            self.lights[new_idx].timer = Instant::now();
            self.lights[new_idx].state = LightState::Green;
            self.lights[active_light_idx].green_duration = Duration::from_secs(5);
            println!("RESET {:?}", self.lights[active_light_idx].green_duration);

            self.time_extended = false;
        }
    }

    pub fn spawn_car(&mut self, direction: Direction) {
        let is_clear =
            self.cars
                .iter()
                .filter(|c| c.origin == direction)
                .all(|c| match direction {
                    Direction::West => c.x > (CAR_WIDTH + SAFETY_GAP),
                    Direction::North => c.y > (CAR_HEIGHT + SAFETY_GAP),
                    Direction::East => c.x + CAR_WIDTH< (WINDOW_WIDTH - CAR_WIDTH - SAFETY_GAP),
                    Direction::South => c.y + CAR_HEIGHT< (WINDOW_HEIGHT - CAR_HEIGHT - SAFETY_GAP),
                });

        if is_clear {
            self.cars.push(Car::new(direction));
        }
    }

    pub fn update_cars(&mut self) {
        let positions: Vec<(i32, i32, Direction, bool, Route)> = self
            .cars
            .iter()
            .map(|c| {
                (
                    c.x,
                    c.y,
                    c.origin,
                    c.has_turned,
                    match c.route {
                        Route::Straight => Route::Straight,
                        Route::Left => Route::Left,
                        Route::Right => Route::Right,
                    },
                )
            })
            .collect();

        for (i, car) in self.cars.iter_mut().enumerate() {
            let mut can_move = true;
            let active_light = self.lights[match car.origin {
                Direction::West => 0,
                Direction::North => 1,
                Direction::East => 2,
                Direction::South => 3,
            }]
            .state;

            let (at_line, stop_pos) = match car.origin {
                Direction::West => (
                    car.x + CAR_SPEED > STOP_LINES.0 - CAR_WIDTH,
                    STOP_LINES.0 - CAR_WIDTH,
                ),
                Direction::North => (
                    car.y + CAR_SPEED > STOP_LINES.1 - CAR_HEIGHT,
                    STOP_LINES.1 - CAR_HEIGHT,
                ),
                Direction::East => (car.x - CAR_SPEED < STOP_LINES.2, STOP_LINES.2),
                Direction::South => (car.y - CAR_SPEED < STOP_LINES.3, STOP_LINES.3),
            };

            // If a red light is active AND we are about to cross the stop line
            if active_light == LightState::Red && !car.has_turned {
                // If we are already past the line, we don't stop (clearing the intersection)
                // If we are about to cross it, we stop and snap to the line
                let already_past = match car.origin {
                    Direction::West => car.x > stop_pos,
                    Direction::North => car.y > stop_pos,
                    Direction::East => car.x < stop_pos,
                    Direction::South => car.y < stop_pos,
                };

                if at_line && !already_past {
                    can_move = false;
                    // Snap to the line so they look perfectly aligned
                    car.x = if car.origin == Direction::West || car.origin == Direction::East {
                        stop_pos
                    } else {
                        car.x
                    };
                    car.y = if car.origin == Direction::North || car.origin == Direction::South {
                        stop_pos
                    } else {
                        car.y
                    };
                }
            }

            if can_move {
                for (j, other) in positions.iter().enumerate() {
                    if i == j {
                        continue;
                    }

                    if car.origin == other.2 {
                        let distance = if !car.has_turned {
                            if !other.3 {
                                match car.origin {
                                    Direction::West => other.0 - car.x,
                                    Direction::East => car.x - other.0,
                                    Direction::North => other.1 - car.y,
                                    Direction::South => car.y - other.1,
                                }
                            } else {
                                1000
                            }
                        } else {
                            // Car HAS turned: Check the NEW axis (Y if it was X, or X if it was Y)
                            if other.3 && car.route == other.4 {
                                match (car.origin, &car.route) {
                                    (Direction::West, Route::Right)
                                    | (Direction::East, Route::Left) => other.1 - car.y,
                                    (Direction::West, Route::Left)
                                    | (Direction::East, Route::Right) => car.y - other.1,
                                    (Direction::North, Route::Right)
                                    | (Direction::South, Route::Left) => car.x - other.0,
                                    (Direction::North, Route::Left)
                                    | (Direction::South, Route::Right) => other.0 - car.x,
                                    _ => 1000,
                                }
                            } else {
                                1000
                            }
                        };

                        if distance > 0 && distance < CAR_WIDTH + SAFETY_GAP {
                            can_move = false;
                            break;
                        }
                    }
                }
            }

            if can_move {
                if !car.has_turned {
                    let should_turn = match (car.origin, &car.route) {
                        (Direction::West, Route::Right) => car.x >= 415,
                        (Direction::East, Route::Right) => car.x <= 450,
                        (Direction::North, Route::Right) => car.y >= 415,
                        (Direction::South, Route::Right) => car.y <= 450,

                        (Direction::West, Route::Left) => car.x >= 450,
                        (Direction::East, Route::Left) => car.x <= 415,
                        (Direction::North, Route::Left) => car.y >= 450,
                        (Direction::South, Route::Left) => car.y <= 415,
                        _ => false,
                    };
                    if should_turn {
                        car.has_turned = true;
                    }
                }

                match (car.origin, car.has_turned, &car.route) {
                    (Direction::West, true, Route::Right) => car.y += CAR_SPEED,
                    (Direction::West, true, Route::Left) => car.y -= CAR_SPEED,
                    (Direction::West, _, _) => car.x += CAR_SPEED,

                    (Direction::East, true, Route::Right) => car.y -= CAR_SPEED,
                    (Direction::East, true, Route::Left) => car.y += CAR_SPEED,
                    (Direction::East, _, _) => car.x -= CAR_SPEED,

                    (Direction::North, true, Route::Right) => car.x -= CAR_SPEED,
                    (Direction::North, true, Route::Left) => car.x += CAR_SPEED,
                    (Direction::North, _, _) => car.y += CAR_SPEED,

                    (Direction::South, true, Route::Right) => car.x += CAR_SPEED,
                    (Direction::South, true, Route::Left) => car.x -= CAR_SPEED,
                    (Direction::South, _, _) => car.y -= CAR_SPEED,
                }
            }
        }

        self.cars.retain(|c| {
            c.x > -50 && c.x < WINDOW_WIDTH + 50 && c.y > -50 && c.y < WINDOW_HEIGHT + 50
        });
    }
}
