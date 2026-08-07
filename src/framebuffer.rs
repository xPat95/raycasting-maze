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

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        let index = (y * self.width + x) * 4;
        self.pixels[index] = color.r;
        self.pixels[index + 1] = color.g;
        self.pixels[index + 2] = color.b;
        self.pixels[index + 3] = color.a;
    }
}
