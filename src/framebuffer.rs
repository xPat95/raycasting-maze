use raylib::prelude::Color;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pixels: Vec<u8>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Framebuffer {
        Framebuffer {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    pub fn clear(&mut self, color: Color) {
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel[0] = color.r;
            pixel[1] = color.g;
            pixel[2] = color.b;
            pixel[3] = color.a;
        }
    }

    pub fn draw_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        let max_x = (x + width).min(self.width);
        let max_y = (y + height).min(self.height);

        for py in y..max_y {
            for px in x..max_x {
                self.set_pixel(px, py, color);
            }
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs());

        if steps == 0 {
            self.set_pixel_if_inside(x0, y0, color);
            return;
        }

        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = x0 as f32 + dx as f32 * t;
            let y = y0 as f32 + dy as f32 * t;
            self.set_pixel_if_inside(x.round() as i32, y.round() as i32, color);
        }
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn draw_pixel(&mut self, x: usize, y: usize, color: Color) {
        self.set_pixel(x, y, color);
    }

    pub fn blend_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = (y * self.width + x) * 4;
        let alpha = color.a as f32 / 255.0;
        let inverse_alpha = 1.0 - alpha;

        self.pixels[index] =
            (color.r as f32 * alpha + self.pixels[index] as f32 * inverse_alpha) as u8;
        self.pixels[index + 1] =
            (color.g as f32 * alpha + self.pixels[index + 1] as f32 * inverse_alpha) as u8;
        self.pixels[index + 2] =
            (color.b as f32 * alpha + self.pixels[index + 2] as f32 * inverse_alpha) as u8;
        self.pixels[index + 3] = 255;
    }

    fn set_pixel_if_inside(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && y >= 0 {
            self.set_pixel(x as usize, y as usize, color);
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = (y * self.width + x) * 4;
        self.pixels[index] = color.r;
        self.pixels[index + 1] = color.g;
        self.pixels[index + 2] = color.b;
        self.pixels[index + 3] = color.a;
    }
}
