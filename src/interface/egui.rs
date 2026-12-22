//! egui integration for GLFW + wgpu.
//! egui-winit only works with winit, so the input translation is done here.
use std::time::Instant;
use egui::{pos2, vec2, Context, Event, Pos2, RawInput, Rect, ViewportId};
use glfw::{Action, Key, MouseButton, Window, WindowEvent};
use wgpu::*;
use crate::interface::painter::Painter;

pub struct EguiResources {
    pub context: Context,
    painter: Painter,
    events: Vec<Event>,
    start: Instant,
}

// State derives Debug, so this needs it too
impl std::fmt::Debug for EguiResources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EguiResources")
    }
}

impl EguiResources {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        Self {
            context: Context::default(),
            painter: Painter::new(device, format),
            events: Vec::new(),
            start: Instant::now(),
        }
    }

    /// Record a GLFW event so egui sees it on the next frame.
    pub fn on_event(&mut self, event: &WindowEvent, window: &mut Window) {
        let modifiers = modifiers(window);
        match *event {
            WindowEvent::CursorPos(x, y) => {
                self.events.push(Event::PointerMoved(to_points(window, x, y)));
            }
            WindowEvent::CursorEnter(false) => {
                // keep the pointer alive while dragging a slider outside the window
                if window.get_mouse_button(MouseButton::Button1) == Action::Release {
                    self.events.push(Event::PointerGone);
                }
            }
            WindowEvent::MouseButton(button, action, _) => {
                let button = match button {
                    MouseButton::Button1 => egui::PointerButton::Primary,
                    MouseButton::Button2 => egui::PointerButton::Secondary,
                    MouseButton::Button3 => egui::PointerButton::Middle,
                    _ => return,
                };
                let (x, y) = window.get_cursor_pos();
                self.events.push(Event::PointerButton {
                    pos: to_points(window, x, y),
                    button,
                    pressed: action == Action::Press,
                    modifiers,
                });
            }
            WindowEvent::Scroll(x, y) => {
                self.events.push(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: vec2(x as f32, y as f32),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers,
                });
            }
            WindowEvent::Key(key, _, action, _) => {
                let pressed = action != Action::Release;
                if pressed && modifiers.command {
                    match key {
                        Key::C => self.events.push(Event::Copy),
                        Key::X => self.events.push(Event::Cut),
                        Key::V => {
                            if let Some(text) = window.get_clipboard_string() {
                                self.events.push(Event::Paste(text));
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(key) = translate_key(key) {
                    self.events.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: action == Action::Repeat,
                        modifiers,
                    });
                }
            }
            WindowEvent::Char(c) if !c.is_control() => {
                self.events.push(Event::Text(c.to_string()));
            }
            WindowEvent::Focus(focused) => self.events.push(Event::WindowFocused(focused)),
            _ => {}
        }
    }

    /// Build the UI and draw it on top of whatever is already in `view`.
    pub fn draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        view: &TextureView,
        window: &mut Window,
        mut build_ui: impl FnMut(&Context),
    ) {
        let (width, height) = window.get_framebuffer_size();
        if width <= 0 || height <= 0 {
            return;
        }
        let window_w = window.get_size().0;

        let scale_x = width as f32 / window_w.max(1) as f32;

        // Egui uses one pixels-per-point value.
        let scale = scale_x;

        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(width as f32 / scale, height as f32 / scale),
            )),
            time: Some(self.start.elapsed().as_secs_f64()),
            focused: window.is_focused(),
            max_texture_side: Some(device.limits().max_texture_dimension_2d as usize),
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        input.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);

        let mut output = self.context.run_ui(input, |ui| build_ui(ui.ctx()));

        for command in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                window.set_clipboard_string(text);
            }
        }

        let shapes = std::mem::take(&mut output.shapes);
        let ppp = output.pixels_per_point;
        let paint_jobs = self.context.tessellate(shapes, ppp);

        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.painter.update_texture(device, queue, *id, delta);
            }
        }

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("egui Encoder"),
        });
        let screen = [width as f32 / ppp, height as f32 / ppp];
        self.painter.paint(device, queue, &mut encoder, view, screen, &paint_jobs);
        queue.submit(std::iter::once(encoder.finish()));

        for id in &output.textures_delta.free {
            self.painter.free_texture(id);
        }
        output.textures_delta.clear(); // egui panics in debug builds if this is skipped
    }
}

/// GLFW cursor coordinates -> egui points (handles Retina and Windows/Linux scaling)
fn to_points(_window: &Window, x: f64, y: f64) -> Pos2 {
    pos2(x as f32, y as f32)
}

fn modifiers(window: &Window) -> egui::Modifiers {
    let down = |a: Key, b: Key| window.get_key(a) != Action::Release || window.get_key(b) != Action::Release;
    let ctrl = down(Key::LeftControl, Key::RightControl);
    let logo = down(Key::LeftSuper, Key::RightSuper);
    let mac = cfg!(target_os = "macos");
    egui::Modifiers {
        alt: down(Key::LeftAlt, Key::RightAlt),
        ctrl,
        shift: down(Key::LeftShift, Key::RightShift),
        mac_cmd: mac && logo,
        command: if mac { logo } else { ctrl },
    }
}

fn translate_key(key: Key) -> Option<egui::Key> {
    macro_rules! keys {
        ($($from:ident => $to:ident),* $(,)?) => {
            match key {
                $(Key::$from => Some(egui::Key::$to),)*
                _ => None,
            }
        };
    }
    keys!(
        A => A, B => B, C => C, D => D, E => E, F => F, G => G, H => H, I => I,
        J => J, K => K, L => L, M => M, N => N, O => O, P => P, Q => Q, R => R,
        S => S, T => T, U => U, V => V, W => W, X => X, Y => Y, Z => Z,
        Num0 => Num0, Num1 => Num1, Num2 => Num2, Num3 => Num3, Num4 => Num4,
        Num5 => Num5, Num6 => Num6, Num7 => Num7, Num8 => Num8, Num9 => Num9,
        Left => ArrowLeft, Right => ArrowRight, Up => ArrowUp, Down => ArrowDown,
        Enter => Enter, KpEnter => Enter, Escape => Escape, Tab => Tab, Space => Space,
        Backspace => Backspace, Delete => Delete, Insert => Insert,
        Home => Home, End => End, PageUp => PageUp, PageDown => PageDown,
        Minus => Minus, Equal => Equals, Period => Period, Comma => Comma,
    )
}