//! The window: its events go in as they come, and it is drawn when the state asks for it.

use crate::draw::{Brush, Card, instance};
use crate::living::Living;
use crate::script::{self, Step};
use rings::focus::{Event, Wake};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Theme, Window, WindowId};

/// An end picture is ready.
struct Ready;

struct Open {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    card: Card,
    brush: Brush,
    window: Arc<Window>,
}

pub struct Wishes {
    pub gl: bool,
    pub play: Vec<Step>,
    pub times: Option<String>,
    pub size: [f64; 2],
    pub dark: Option<bool>,
}

struct Show {
    living: Living,
    wishes: Wishes,
    display: OwnedDisplayHandle,
    open: Option<Open>,
    failed: Option<String>,
    begun: Instant,
    hand: [f64; 2],
    /// The first event that is not on the screen yet.
    since: Option<Instant>,
    frame: Option<Instant>,
    /// The next step of a written hand, and when.
    step: usize,
    due: f64,
}

pub fn run(make: impl FnOnce(Box<dyn Fn() + Send>) -> Result<Living, String>, wishes: Wishes) -> Result<(), String> {
    let events = EventLoop::<Ready>::with_user_event().build().map_err(|e| e.to_string())?;
    let proxy = events.create_proxy();
    let mut living = make(Box::new(move || {
        // the window may be gone already
        let _ = proxy.send_event(Ready);
    }))?;
    living.dark = wishes.dark.unwrap_or(false);
    let mut show = Show {
        living,
        wishes,
        display: events.owned_display_handle(),
        open: None,
        failed: None,
        begun: Instant::now(),
        hand: [0.0; 2],
        since: None,
        frame: None,
        step: 0,
        due: 800.0,
    };
    events.run_app(&mut show).map_err(|e| e.to_string())?;
    if let Some(e) = show.failed {
        return Err(e);
    }
    let told = format!("{}\n{}", show.open.as_ref().map_or(String::new(), |o| o.card.name()), show.living.notes.told());
    match &show.wishes.times {
        Some(path) => std::fs::write(path, told).map_err(|e| format!("{path}: {e}")),
        None => Ok(()),
    }
}

impl Show {
    fn now(&self) -> f64 {
        self.begun.elapsed().as_secs_f64() * 1e3
    }
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Open, String> {
        let [w, h] = self.wishes.size;
        let window = events
            .create_window(
                Window::default_attributes()
                    .with_title("Everything we make, in one view")
                    .with_inner_size(LogicalSize::new(w, h)),
            )
            .map_err(|e| e.to_string())?;
        let window = Arc::new(window);
        let with = |gl: bool| -> Result<(wgpu::Surface<'static>, Card), String> {
            let instance = instance(gl, Some(Box::new(self.display.clone())));
            let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
            let card = Card::new(&instance, Some(&surface))?;
            Ok((surface, card))
        };
        let (surface, card) = if self.wishes.gl {
            with(true)?
        } else {
            with(false).or_else(|v| with(true).map_err(|g| format!("neither Vulkan ({v}) nor OpenGL ({g})")))?
        };
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&card.adapter, size.width.max(1), size.height.max(1))
            .ok_or("the card cannot draw into this window")?;
        // the colours are mixed as the page mixes them, in the values as they are
        config.format = config.format.remove_srgb_suffix();
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&card.device, &config);
        let brush = Brush::new(&card, config.format, &self.living.fonts);
        if self.wishes.dark.is_none() {
            self.living.dark = window.theme() == Some(Theme::Dark);
        }
        Ok(Open { surface, config, card, brush, window })
    }
    fn resized(&mut self) {
        let now = self.now();
        let Some(o) = &mut self.open else { return };
        let (size, zoom) = (o.window.inner_size(), o.window.scale_factor());
        if size.width == 0 || size.height == 0 {
            return;
        }
        (o.config.width, o.config.height) = (size.width, size.height);
        o.surface.configure(&o.card.device, &o.config);
        self.living.resized([f64::from(size.width) / zoom, f64::from(size.height) / zoom], zoom, now);
    }
    /// Something came in: at once on the way to the screen.
    fn touched(&mut self) {
        self.since.get_or_insert_with(Instant::now);
        if let Some(o) = &self.open {
            o.window.request_redraw();
        }
    }
    fn draw(&mut self) {
        let now = self.now();
        let Some(o) = &mut self.open else { return };
        let texture = match o.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                drop(t);
                return self.again();
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => return self.again(),
            _ => return,
        };
        if !self.living.build(&mut o.brush, now) {
            // nothing to show yet: the paper alone
            o.brush.build(self.living.palette(), &self.living.fonts, &[]);
        }
        let view = texture.texture.create_view(&Default::default());
        self.living.draw(&mut o.brush, &o.card, &view, [o.config.width, o.config.height]);
        o.window.pre_present_notify();
        o.card.queue.present(texture);
        let shown = Instant::now();
        let ms = |a: Instant| (shown - a).as_secs_f64() * 1e3;
        if let Some(t) = self.since.take() {
            self.living.notes.shown.push(ms(t));
        }
        if let Some(t) = self.frame.filter(|_| self.living.focus.glide.is_some()) {
            self.living.notes.apart.push(ms(t));
        }
        self.frame = self.living.focus.glide.is_some().then_some(shown);
        if self.living.wake() == Wake::Now {
            o.window.request_redraw();
        }
    }
    fn again(&mut self) {
        self.resized();
        if let Some(o) = &self.open {
            o.window.request_redraw();
        }
    }
    /// The written hand does what is due.
    fn play(&mut self, events: &ActiveEventLoop) {
        if self.living.last.is_none() {
            return;
        }
        while self.now() >= self.due && self.step < self.wishes.play.len() {
            let step = self.wishes.play[self.step].clone();
            self.step += 1;
            let now = self.now();
            match step {
                Step::Wait(ms) => self.due = now + ms,
                step => {
                    if let Err(e) = script::act(&mut self.living, &step, &mut self.hand, now) {
                        self.failed = Some(e);
                        return events.exit();
                    }
                    self.touched();
                }
            }
        }
        if !self.wishes.play.is_empty() && self.step == self.wishes.play.len() && self.now() >= self.due {
            events.exit();
        }
    }
}

impl ApplicationHandler<Ready> for Show {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_none() {
            match self.open(events) {
                Ok(o) => {
                    self.open = Some(o);
                    self.resized();
                    self.touched();
                }
                Err(e) => {
                    self.failed = Some(e);
                    events.exit();
                }
            }
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, _: Ready) {
        if let Some(o) = &self.open {
            o.window.request_redraw();
        }
    }
    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let (StartCause::ResumeTimeReached { .. }, Some(o)) = (cause, &self.open) {
            o.window.request_redraw();
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.play(events);
        let at = |ms: f64| self.begun + Duration::from_secs_f64((ms / 1e3).max(0.0));
        let mut next = match self.living.wake() {
            Wake::At(t) => Some(at(t)),
            _ => None,
        };
        if self.step < self.wishes.play.len() || !self.wishes.play.is_empty() {
            let due = at(self.due.max(self.now() + 1.0));
            next = Some(next.map_or(due, |n| n.min(due)));
        }
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let now = self.now();
        let zoom = self.open.as_ref().map_or(1.0, |o| o.window.scale_factor());
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.resized();
                self.touched();
            }
            WindowEvent::ThemeChanged(t) if self.wishes.dark.is_none() => {
                self.living.dark = t == Theme::Dark;
                self.touched();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.hand = [position.x / zoom, position.y / zoom];
                self.living.moved(self.hand, now);
                let icon = if self.living.button(self.hand).is_some() || self.living.focus.aim.is_some() {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                };
                if let Some(o) = &self.open {
                    o.window.set_cursor(icon);
                }
                self.touched();
            }
            WindowEvent::CursorLeft { .. } => {
                self.living.step(Event::Gone, now);
                self.touched();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let by = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -100.0 * f64::from(y),
                    MouseScrollDelta::PixelDelta(p) => -p.y / zoom,
                };
                self.living.wheel(self.hand, by, now);
                self.touched();
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                match state {
                    ElementState::Pressed => self.living.pressed(self.hand, now),
                    ElementState::Released => self.living.released(self.hand, now),
                }
                self.touched();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Escape) | Key::Character("q") => return events.exit(),
                    Key::Character("t") => self.living.times = !self.living.times,
                    Key::Character("d") => self.living.dark = !self.living.dark,
                    Key::Character("h") => self.living.step(Event::Hovers(!self.living.focus.hovers), now),
                    Key::Character("a") => self.living.step(Event::AllBack, now),
                    Key::Named(NamedKey::ArrowUp) => self.living.step(Event::Turn(1.0), now),
                    Key::Named(NamedKey::ArrowDown) => self.living.step(Event::Turn(-1.0), now),
                    _ => return,
                }
                self.touched();
            }
            _ => {}
        }
    }
}
