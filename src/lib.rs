// Steps
// we need an infinite loop where will be listening for user input
// and based on that input will spawn cars
// the cars will have to respect the traffic lights
// there should be a safety distance between cars
// if one vehicle stops the ones behind it should too
// traffic lights are only green and red
// lights should be adjustable to the lane traffic load

use std::time::{Duration, Instant};

use rand::Rng;
use sdl2::pixels::Color;

const WINDOW_WIDTH: i16 = 900;
const WINDOW_HEIGHT: i16 = 900;
const CAR_WIDTH: i16 = 30;
const CAR_HEIGHT: i16 = 30;
const SAFETY_GAP: i16 = 10;
const LANE_LENGTH: i16 = (WINDOW_WIDTH / 2) - 40;

// first we define the enums
pub enum LightState {
    Red,
    Green,
}

#[derive(PartialEq, Eq)]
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
    x: i16,
    y: i16,
    origin: Direction,
    route: Route,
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
            Direction::South => (450, WINDOW_HEIGHT),
            Direction::North => (415, 0),
            Direction::West => (0, 450),
            Direction::East => (WINDOW_WIDTH, 415),
        };

        Car {
            x: x,
            y: y,
            origin: direction,
            route: route,
        }
    }

    pub fn get_color(&self) -> Color {
        match self.route {
            Route::Left => Color::RGB(128, 0, 128),       // Purple
            Route::Straight => Color::RGB(255, 255, 255), // White
            Route::Right => Color::RGB(255, 165, 0),      // Orange
        }
    }

    fn turn_left(&mut self) {
        let can_turn = match self.origin {
            Direction::West => self.x >= 467,
            Direction::North => self.y >= 467,
            Direction::East => self.x <= 432,
            Direction::South => self.y <= 432,
        };
    }
    fn turn_right(&mut self) {
        match self.origin {
            Direction::West => self.x >= 432,
            Direction::North => self.y >= 432,
            Direction::East => self.x <= 467,
            Direction::South => self.y <= 467,
        };
    }
    fn go_straight(&mut self) {}
}

struct TrafficLight {
    state: LightState,
    timer: Instant,
    green_duration: Duration,
}

pub struct IntersectionState {
    cars: Vec<Car>,
    active_route: Direction,
    lights: [TrafficLight; 4],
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
        }
    }

    fn update_lights(&mut self) {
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

        if queue_volume >= capacity {
            self.lights[active_light_idx].green_duration += Duration::from_secs(2);
            return;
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
            self.lights[new_idx].green_duration = Duration::from_secs(5);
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
                    Direction::East => c.x > WINDOW_WIDTH - (CAR_WIDTH + SAFETY_GAP),
                    Direction::South => c.y > WINDOW_HEIGHT - (CAR_HEIGHT + SAFETY_GAP),
                });

        if !is_clear {
            return;
        }

        let new_car = Car::new(direction);
        self.cars.push(new_car);
    }

    pub fn update_cars(&mut self) {
        // delete the cars that went out of the window
        self.cars.retain(|c| match c.origin {
            Direction::West => c.x <= WINDOW_WIDTH,
            Direction::North => c.y <= WINDOW_HEIGHT,
            Direction::East => c.x >= -WINDOW_WIDTH,
            Direction::South => c.y >= -WINDOW_HEIGHT,
        });

        for c in self.cars.iter_mut() {
            if self.lights.
            match c.route {
                Route::Left => c.turn_left(),
                Route::Right => c.turn_right(),
                Route::Straight => c.go_straight(),
            };
        }
    }
}
