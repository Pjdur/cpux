//! Core of the GUI framework

use crate::widget::Widget;
use image::{Rgba, RgbaImage};
use pixels::{Pixels, SurfaceTexture};
use std::time::{Duration, Instant};
use winit::{
    dpi::LogicalSize,
    event::{ElementState, Event, KeyboardInput, MouseButton, VirtualKeyCode, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TypedEvent {
    Char(char),
    Backspace,
}

pub struct AppContext {
    pub widgets: Vec<Box<dyn Widget>>,
    pub clicked_id: Option<String>,
    pub active_focus: Option<String>,
    pub last_typed_char: Option<TypedEvent>,
    pub is_animating: bool,
}

impl AppContext {
    pub fn was_clicked(&self, id: &str) -> bool {
        self.clicked_id.as_deref() == Some(id)
    }

    pub fn find_widget_mut<'a, T: 'static>(&'a mut self, id: &str) -> Option<&'a mut T> {
        for widget in &mut self.widgets {
            if widget.id() == Some(id) {
                return widget.as_any_mut().downcast_mut::<T>();
            }
            if let Some(found_widget) = widget.find_child_mut(id) {
                return found_widget.as_any_mut().downcast_mut::<T>();
            }
        }
        None
    }
}

pub struct App {
    event_loop: Option<EventLoop<()>>,
    window: Window,
    pixels: Pixels,
    framebuffer: RgbaImage,
    pub widgets: Vec<Box<dyn Widget>>,
}

impl App {
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        let event_loop = EventLoop::new();
        let window = WindowBuilder::new()
            .with_title(title)
            .with_inner_size(LogicalSize::new(width, height))
            .build(&event_loop)
            .unwrap();

        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        let pixels = Pixels::new(width, height, surface_texture).unwrap();
        let framebuffer = RgbaImage::new(width, height);

        Self {
            event_loop: Some(event_loop),
            window,
            pixels,
            framebuffer,
            widgets: Vec::new(),
        }
    }

    pub fn set_root(&mut self, widget: impl Widget + 'static) {
        self.widgets = vec![Box::new(widget)];
    }

    pub fn run<F>(mut self, mut update_logic: F)
    where
        F: 'static + FnMut(&mut AppContext),
    {
        let mut cursor_pos = (0, 0);
        let event_loop = self.event_loop.take().unwrap();

        let window = self.window;
        let mut pixels = self.pixels;
        let mut framebuffer = self.framebuffer;

        let mut context = AppContext {
            widgets: self.widgets,
            clicked_id: None,
            active_focus: None,
            last_typed_char: None,
            is_animating: false,
        };

        let frame_duration = Duration::from_millis(16); // ~60 FPS
        let mut next_frame_time = Instant::now() + frame_duration;

        event_loop.run(move |event, _, control_flow| {
            context.clicked_id = None;
            context.last_typed_char = None;

            match event {
                Event::MainEventsCleared => {
                    if context.is_animating {
                        update_logic(&mut context);
                        window.request_redraw();
                    }
                }

                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,

                    WindowEvent::Resized(size) => {
                        if size.width > 0 && size.height > 0 {
                            let _ = pixels.resize_surface(size.width, size.height);
                            let _ = pixels.resize_buffer(size.width, size.height);
                            framebuffer = RgbaImage::new(size.width, size.height);
                            window.request_redraw();
                        }
                    }

                    WindowEvent::CursorMoved { position, .. } => {
                        if let Ok(mapped_pos) =
                            pixels.window_pos_to_pixel((position.x as f32, position.y as f32))
                        {
                            cursor_pos = (mapped_pos.0 as i32, mapped_pos.1 as i32);
                        }
                    }

                    WindowEvent::MouseInput { state, button, .. } => {
                        if state == ElementState::Pressed && button == MouseButton::Left {
                            for widget in &mut context.widgets {
                                if let Some(id) = widget.handle_click(cursor_pos.0, cursor_pos.1) {
                                    context.clicked_id = Some(id);
                                    break;
                                }
                            }
                            update_logic(&mut context);
                            window.request_redraw();
                        }
                    }

                    WindowEvent::ReceivedCharacter(c) => {
                        if !c.is_control() {
                            context.last_typed_char = Some(TypedEvent::Char(c));
                            update_logic(&mut context);
                            window.request_redraw();
                        }
                    }

                    WindowEvent::KeyboardInput {
                        input:
                            KeyboardInput {
                                state: ElementState::Pressed,
                                virtual_keycode: Some(VirtualKeyCode::Back),
                                ..
                            },
                        ..
                    } => {
                        context.last_typed_char = Some(TypedEvent::Backspace);
                        update_logic(&mut context);
                        window.request_redraw();
                    }

                    _ => {}
                },

                Event::RedrawRequested(_) => {
                    let size = window.inner_size();
                    if size.width > 0 && size.height > 0 {
                        framebuffer
                            .pixels_mut()
                            .for_each(|p| *p = Rgba([255, 255, 255, 255]));

                        for widget in &mut context.widgets {
                            widget.draw(&mut framebuffer);
                        }

                        pixels
                            .frame_mut()
                            .copy_from_slice(framebuffer.as_raw());
                        pixels.render().unwrap();
                    }
                }
                _ => {}
            }

            // Set control flow based on animation state
            if context.is_animating {
                let now = Instant::now();
                if now >= next_frame_time {
                    next_frame_time = now + frame_duration;
                    *control_flow = ControlFlow::Poll;
                } else {
                    *control_flow = ControlFlow::WaitUntil(next_frame_time);
                }
            } else {
                *control_flow = ControlFlow::Wait;
            }
        });
    }
}