#![allow(dead_code, unused_variables)]
mod graphics;
mod physics;
mod game;
mod util;

use std::time::Instant;

use graphics::Graphics;
use game::Game;
use winit::event_loop::{ControlFlow, EventLoop, ActiveEventLoop, EventLoopProxy};
use winit::application::ApplicationHandler;
use winit::window::{Window, WindowId};
use winit::event::WindowEvent;

const MAX_FRAME_RATE: f64 = 100.;
const MIN_FRAME_RATE: f64 = 5.;

enum Initializer {
    Init(Option<EventLoopProxy<Graphics>>),
    Ready(Game, Instant),
}

impl Initializer {
    fn new(event_loop: &EventLoop<Graphics>) -> Self {
        Self::Init(Some(event_loop.create_proxy()))
    }
}

impl ApplicationHandler<Graphics> for Initializer {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Init(proxy) = self {
            if let Some(proxy) = proxy.take() {
                let mut win_attr = Window::default_attributes();
                win_attr = win_attr.with_inner_size(winit::dpi::Size::Physical(winit::dpi::PhysicalSize { width: 1920, height: 1080} ));
                win_attr = win_attr.with_title("Tethys");
                let window = event_loop.create_window(win_attr).expect("Create window error");

                // let monitor = window.current_monitor().unwrap();
                // let size = monitor.size();
                // let _ = window.request_inner_size(size);
                // window.set_outer_position(winit::dpi::PhysicalPosition::new(0, 0));

                pollster::block_on(Graphics::create(window, proxy));
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, graphics: Graphics) {
        // Request a redraw now that graphics are ready
        graphics.request_redraw();
        *self = Self::Ready(Game::new(graphics), Instant::now());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        if let Self::Ready(game, last_time) = self {
            if let WindowEvent::RedrawRequested = event {
                while last_time.elapsed().as_secs_f64() < 1./MAX_FRAME_RATE { // FPS cap
                    continue;
                }
                let mut delta_t = last_time.elapsed().as_secs_f64();
                if delta_t > 1./MIN_FRAME_RATE {
                    delta_t = 1./MAX_FRAME_RATE;
                }
                *last_time = Instant::now();
                game.update(delta_t);
                game.draw()
            };

            let close = game.window_event(event);
            if close {
                event_loop.exit();
            }
        }
    }
}

fn main() {
    let event_loop = EventLoop::<Graphics>::with_user_event().build().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut initializer = Initializer::new(&event_loop);

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("error")).init();
    let _ = event_loop.run_app(&mut initializer);
}
