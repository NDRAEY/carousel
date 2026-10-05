use crate::core::ctxt::Ctxt;
use raylib::{
    drawing::{RaylibDraw, RaylibDrawHandle},
    ffi::{Color, Rectangle, Vector2},
};

/// Defines a single command for drawing context
#[derive(Debug, Clone)]
pub enum DrawCommand {
    /// Clears a background with specified color
    ClearBackground(Color),

    /// Draws a rect
    Rect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        rotation: f32,
        color: Color,
    },

    /// Draws a circle
    Circle {
        center_x: i32,
        center_y: i32,
        radius: f32,
        color: Color,
    },
}

/// Defines a singe draw call context
pub struct DrawCtxt<'ctxt> {
    /// A draw handle
    handle: RaylibDrawHandle<'ctxt>,
}

/// Draw context implementation
impl<'ctxt> DrawCtxt<'ctxt> {
    /// Creates new draw context
    pub fn new(ctxt: &'ctxt mut Ctxt) -> Self {
        Self {
            handle: ctxt.raylib.draw(),
        }
    }

    /// Draws a rectangle without rotation
    fn draw_rect_without_rotation(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        color: Color,
    ) {
        self.handle.draw_rectangle(x, y, width, height, color);
    }

    /// Draws a rectangle with rotation
    fn draw_rect_with_rotation(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        rotation: f32,
        color: Color,
    ) {
        let rectangle = Rectangle::new(x as f32, y as f32, width as f32, height as f32);
        self.handle.draw_rectangle_pro(
            rectangle,
            Vector2::new(width as f32 / 2.0, height as f32 / 2.0),
            rotation,
            color,
        );
    }

    /// Draws a rectangle
    fn draw_rect(&mut self, x: i32, y: i32, rotation: f32, width: i32, height: i32, color: Color) {
        if rotation > 0.0 {
            self.draw_rect_with_rotation(x, y, width, height, rotation, color)
        } else {
            self.draw_rect_without_rotation(x, y, width, height, color)
        }
    }

    /// Draws a circle
    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: f32, color: Color) {
        self.handle.draw_circle(center_x, center_y, radius, color);
    }

    /// Performs a single command
    fn perform_command(&mut self, command: DrawCommand) {
        match command {
            DrawCommand::ClearBackground(color) => self.handle.clear_background(color),
            DrawCommand::Rect {
                x,
                y,
                width,
                height,
                rotation,
                color,
            } => self.draw_rect(x, y, rotation, width, height, color),
            DrawCommand::Circle {
                center_x,
                center_y,
                radius,
                color,
            } => self.draw_circle(center_x, center_y, radius, color),
        }
    }

    /// Performs all the passed drawing commands
    pub fn perform(&mut self, queue: Vec<DrawCommand>) {
        for command in queue {
            self.perform_command(command)
        }
    }
}
