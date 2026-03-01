use std::time::Duration;

use rand::Rng;
use road_intersection::*;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;

pub fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window("Oujda", WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump()?;
    let mut state = IntersectionState::new();
    let mut rng = rand::thread_rng();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'running;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => state.spawn_car(Direction::South),
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => state.spawn_car(Direction::North),
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => state.spawn_car(Direction::East),
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => state.spawn_car(Direction::West),
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => {
                    let random_dir = match rng.gen_range(0..4) {
                        0 => Direction::North,
                        1 => Direction::South,
                        2 => Direction::East,
                        _ => Direction::West,
                    };
                    state.spawn_car(random_dir);
                }
                _ => {}
            }
        }

        state.update_lights();
        state.update_cars();

        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(255, 255, 255));

        canvas.draw_line((0, 415), (WINDOW_WIDTH, 415))?;
        canvas.draw_line((0, 450), (WINDOW_WIDTH, 450))?;
        canvas.draw_line((0, 485), (WINDOW_WIDTH, 485))?;

        canvas.draw_line((415, 0), (415, WINDOW_HEIGHT))?;
        canvas.draw_line((450, 0), (450, WINDOW_HEIGHT))?;
        canvas.draw_line((485, 0), (485, WINDOW_HEIGHT))?;

        for (i, light) in state.lights.iter().enumerate() {
            let color = if light.state == LightState::Red {
                Color::RGB(255, 0, 0)
            } else {
                Color::RGB(0, 255, 0)
            };
            canvas.set_draw_color(color);

            let light_rect = match i {
                0 => Rect::new(380, 485, 35, 35),
                1 => Rect::new(380, 380, 35, 35),
                2 => Rect::new(485, 380, 35, 35),
                3 => Rect::new(485, 485, 35, 35),
                _ => Rect::new(0, 0, 0, 0),
            };
            canvas.draw_rect(light_rect)?;
        }

        for car in &state.cars {
            canvas.set_draw_color(car.get_color());
            canvas.fill_rect(Rect::new(car.x, car.y, CAR_WIDTH as u32, CAR_HEIGHT as u32))?;
        }

        canvas.present();
        ::std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
