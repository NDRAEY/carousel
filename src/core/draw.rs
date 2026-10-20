use crate::core::{
    assets::{AssetsCtxt, TextureId},
    color::Color,
    ctxt::Ctxt,
    settings::DrawSettings,
};
use raylib::{
    drawing::{RaylibDraw, RaylibDrawHandle},
    ffi::{Rectangle, Vector2},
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

    /// Draws a triangle
    Triangle {
        v1: (i32, i32),
        v2: (i32, i32),
        v3: (i32, i32),
        color: Color,
    },

    /// Draws a polygon
    Poly {
        x: i32,
        y: i32,
        sides: i32,
        radius: f32,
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

    /// Draws a texture
    Texture {
        x: i32,
        y: i32,
        scale: f32,
        rotation: f32,
        id: TextureId,
    },

    /// Draws a line
    Line {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        thick: f32,
        color: Color,
    },
}

/// Defines a singe draw call context
#[allow(unused)]
pub struct DrawCtxt<'ctxt> {
    /// Draw settings
    settings: DrawSettings,

    /// Assets context reference
    assets: &'ctxt AssetsCtxt,

    /// A draw handle
    handle: RaylibDrawHandle<'ctxt>,
}

/// Draw context implementation
impl<'ctxt> DrawCtxt<'ctxt> {
    /// Creates new draw context
    pub fn new(ctxt: &'ctxt mut Ctxt) -> Self {
        Self {
            settings: ctxt.stage.settings.draw,
            assets: &ctxt.assets,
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
        self.handle
            .draw_rectangle(x - width / 2, y - height / 2, width, height, color);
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
    fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, rotation: f32, color: Color) {
        if rotation != 0.0 {
            self.draw_rect_with_rotation(x, y, width, height, rotation, color)
        } else {
            self.draw_rect_without_rotation(x, y, width, height, color)
        }
    }

    /// Draws a triangle
    fn draw_triangle(&mut self, v1: (i32, i32), v2: (i32, i32), v3: (i32, i32), color: Color) {
        self.handle.draw_triangle(
            Vector2::new(v1.0 as f32, v1.1 as f32),
            Vector2::new(v2.0 as f32, v2.1 as f32),
            Vector2::new(v3.0 as f32, v3.1 as f32),
            color,
        );
    }

    /// Draws a polygon
    fn draw_poly(&mut self, x: i32, y: i32, sides: i32, radius: f32, rotation: f32, color: Color) {
        self.handle.draw_poly(
            Vector2::new(x as f32, y as f32),
            sides,
            radius,
            rotation,
            color,
        )
    }

    /// Draws a circle
    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: f32, color: Color) {
        self.handle.draw_circle(center_x, center_y, radius, color);
    }

    /// Draws a line
    fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, thick: f32, color: Color) {
        if thick != 1.0 {
            self.handle.draw_line_ex(
                Vector2::new(x1 as f32, y1 as f32),
                Vector2::new(x2 as f32, y2 as f32),
                thick,
                color,
            );
        } else {
            self.handle.draw_line(x1, y1, x2, y2, color);
        }
    }

    /// Draws a texture without rotation
    fn draw_texture_without_rotation(&mut self, x: i32, y: i32, scale: f32, id: TextureId) {
        let texture = self
            .assets
            .get_texture(id)
            .expect(&format!("no texture matching id: `{id:?}`"));

        if scale != 1.0 {
            self.handle.draw_texture_ex(
                texture,
                Vector2::new(
                    (x - texture.width / 2) as f32,
                    (y - texture.height / 2) as f32,
                ),
                0.0,
                scale,
                Color::WHITE,
            );
        } else {
            self.handle.draw_texture(
                texture,
                x - texture.width / 2,
                y - texture.height / 2,
                Color::WHITE,
            );
        }
    }

    /// Draws a texture with rotation
    fn draw_texture_with_rotation(
        &mut self,
        x: i32,
        y: i32,
        scale: f32,
        rotation: f32,
        id: TextureId,
    ) {
        let texture = self
            .assets
            .get_texture(id)
            .expect(&format!("no texture matching id: `{id:?}`"));

        if scale != 1.0 {
            self.handle.draw_texture_ex(
                texture,
                Vector2::new(
                    x as f32 - (texture.width as f32 * scale),
                    y as f32 - (texture.height as f32 * scale),
                ),
                rotation,
                scale,
                Color::WHITE,
            );
        } else {
            self.handle.draw_texture_ex(
                texture,
                Vector2::new(x as f32, y as f32),
                rotation,
                1.0,
                Color::WHITE,
            );
        }
    }

    /// Draws a texture
    fn draw_texture(&mut self, x: i32, y: i32, scale: f32, rotation: f32, id: TextureId) {
        if rotation != 0.0 {
            self.draw_texture_without_rotation(x, y, scale, id);
        } else {
            self.draw_texture_with_rotation(x, y, scale, rotation, id);
        }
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
            } => self.draw_rect(x, y, width, height, rotation, color),
            DrawCommand::Triangle { v1, v2, v3, color } => self.draw_triangle(v1, v2, v3, color),
            DrawCommand::Poly {
                x,
                y,
                sides,
                radius,
                rotation,
                color,
            } => self.draw_poly(x, y, sides, radius, rotation, color),
            DrawCommand::Circle {
                center_x,
                center_y,
                radius,
                color,
            } => self.draw_circle(center_x, center_y, radius, color),
            DrawCommand::Line {
                x1,
                y1,
                x2,
                y2,
                thick,
                color,
            } => self.draw_line(x1, y1, x2, y2, thick, color),
            DrawCommand::Texture {
                x,
                y,
                scale,
                rotation,
                id,
            } => self.draw_texture(x, y, scale, rotation, id),
        }
    }

    /// Performs all the passed drawing commands
    pub fn perform(&mut self, queue: Vec<DrawCommand>) {
        for command in queue {
            self.perform_command(command)
        }
    }
}
