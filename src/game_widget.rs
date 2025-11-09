use eframe::egui;

// Game Boy classic color palette (4 shades of green)
const GAMEBOY_PALETTE: [egui::Color32; 4] = [
    egui::Color32::from_rgb(15, 56, 15),    // Darkest green (0)
    egui::Color32::from_rgb(48, 98, 48),    // Dark green (1)
    egui::Color32::from_rgb(139, 172, 15),  // Light green (2)
    egui::Color32::from_rgb(155, 188, 15),  // Lightest green (3)
];

// GameWidget - A simple 2D Game Boy-style pixel buffer renderer (no game logic)
pub struct GameWidget {
    width: usize,
    height: usize,
    pixels: Vec<u8>,  // 0-255 greyscale values (mapped to 4-color palette)
    pixel_size: f32,  // Size of each pixel when rendered
    pub enable_distortion: bool,  // Toggle screen warping effect (F1)
    pub enable_glow: bool,  // Toggle pixel glow effect (F2)
}

impl GameWidget {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
            pixel_size: 8.0,
            enable_distortion: true,
            enable_glow: true,
        }
    }

    // Set a pixel to a greyscale value (0 = black, 255 = white)
    // Will be mapped to Game Boy palette on render
    pub fn set_pixel(&mut self, x: usize, y: usize, value: u8) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = value;
        }
    }

    // Clear the screen to a specific greyscale value
    pub fn clear(&mut self, value: u8) {
        self.pixels.fill(value);
    }

    // Draw a rectangle
    pub fn draw_rect(&mut self, x: usize, y: usize, w: usize, h: usize, value: u8) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, value);
            }
        }
    }

    // Draw a simple 3x5 pixel character (minimal pixel font)
    fn draw_char(&mut self, x: usize, y: usize, c: char, value: u8) {
        let glyph = match c {
            '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
            '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
            '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
            '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
            '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
            '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
            '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
            '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
            '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
            '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
            'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
            'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
            'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
            'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
            'E' => [0b111, 0b100, 0b111, 0b100, 0b111],
            'F' => [0b111, 0b100, 0b111, 0b100, 0b100],
            'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
            'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
            'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
            'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
            'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
            'N' => [0b101, 0b111, 0b111, 0b111, 0b101],
            'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
            'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
            'R' => [0b111, 0b101, 0b110, 0b101, 0b101],
            'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
            'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
            'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
            'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
            'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
            'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
            ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
            ' ' => [0b000, 0b000, 0b000, 0b000, 0b000],
            '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
            _ => [0b111, 0b101, 0b101, 0b101, 0b111], // default
        };

        for (dy, &row) in glyph.iter().enumerate() {
            for dx in 0..3 {
                if (row >> (2 - dx)) & 1 == 1 {
                    self.set_pixel(x + dx, y + dy, value);
                }
            }
        }
    }

    // Draw text using pixel font
    pub fn draw_text(&mut self, x: usize, y: usize, text: &str, value: u8) {
        let mut offset = 0;
        for c in text.chars() {
            self.draw_char(x + offset, y, c, value);
            offset += 4; // 3 pixel width + 1 pixel spacing
        }
    }

    // Convert greyscale value (0-255) to Game Boy palette index (0-3)
    fn greyscale_to_palette_index(value: u8) -> usize {
        match value {
            0..=63 => 0,      // Darkest
            64..=127 => 1,    // Dark
            128..=191 => 2,   // Light
            192..=255 => 3,   // Lightest
        }
    }

    // Apply CRT effect to a color (darkening for scanlines)
    fn apply_crt_effect(color: egui::Color32, y: usize, pixel_size: f32) -> egui::Color32 {
        // Create scanline effect - darken every other pixel row
        let scanline_factor = if y % 2 == 0 { 0.85 } else { 1.0 };

        // Apply subtle vignette/edge darkening
        let r = (color.r() as f32 * scanline_factor) as u8;
        let g = (color.g() as f32 * scanline_factor) as u8;
        let b = (color.b() as f32 * scanline_factor) as u8;

        egui::Color32::from_rgb(r, g, b)
    }

    // Calculate 2D pincushion distortion offset for CRT curvature
    // Returns (x_offset, y_offset) based on distance from screen center
    fn calculate_barrel_distortion(x: usize, y: usize, width: usize, height: usize) -> (f32, f32) {
        // Normalize coordinates to -1.0 to 1.0 range (center at 0)
        // Add 0.5 to sample from pixel centers for smoother interpolation
        let normalized_x = ((x as f32 + 0.5) / width as f32) * 2.0 - 1.0;
        let normalized_y = ((y as f32 + 0.5) / height as f32) * 2.0 - 1.0;

        // Calculate distance from center
        let r_squared = normalized_x * normalized_x + normalized_y * normalized_y;

        // Pincushion distortion formula: new_pos = pos * (1 - k * r^2)
        // Negative coefficient creates outward bowing (CRT bulge effect)
        // Reduced strength for less jitter
        let distortion_strength = 0.12;
        let distortion_factor = 1.0 - distortion_strength * r_squared;

        // Apply distortion - calculate how much to offset from original position
        let distorted_x = normalized_x * distortion_factor;
        let distorted_y = normalized_y * distortion_factor;

        // Convert back to pixel offsets
        let x_offset = (distorted_x - normalized_x) * (width as f32 / 2.0);
        let y_offset = (distorted_y - normalized_y) * (height as f32 / 2.0);

        (x_offset, y_offset)
    }

    // Render the widget with CRT overlay
    pub fn show(&self, ui: &mut egui::Ui) {
        let (rect, _response) = ui.allocate_exact_size(
            egui::vec2(
                self.width as f32 * self.pixel_size,
                self.height as f32 * self.pixel_size,
            ),
            egui::Sense::hover(),
        );

        let painter = ui.painter();

        // First pass: Draw all black pixels
        for y in 0..self.height {
            for x in 0..self.width {
                let value = self.pixels[y * self.width + x];
                if value != 0 {
                    continue; // Skip lit pixels
                }

                let palette_idx = Self::greyscale_to_palette_index(value);
                let base_color = GAMEBOY_PALETTE[palette_idx];
                let color = Self::apply_crt_effect(base_color, y, self.pixel_size);

                // Calculate 2D barrel distortion for this pixel
                let (x_offset, y_offset) = if self.enable_distortion {
                    Self::calculate_barrel_distortion(x, y, self.width, self.height)
                } else {
                    (0.0, 0.0)
                };

                let center_x = rect.min.x + x as f32 * self.pixel_size + x_offset;
                let center_y = rect.min.y + y as f32 * self.pixel_size + y_offset;

                // Draw black pixel
                let pixel_rect = egui::Rect::from_min_size(
                    egui::pos2(center_x, center_y),
                    egui::vec2(self.pixel_size * 0.95, self.pixel_size * 0.95),
                );
                painter.rect_filled(pixel_rect, 1.0, color);
            }
        }

        // Second pass: Draw exponential decay glow from lit pixels (if enabled)
        if self.enable_glow {
            for y in 0..self.height {
                for x in 0..self.width {
                    let value = self.pixels[y * self.width + x];
                    if value == 0 {
                        continue; // Skip black pixels
                    }

                    let palette_idx = Self::greyscale_to_palette_index(value);
                    let base_color = GAMEBOY_PALETTE[palette_idx];
                    let color = Self::apply_crt_effect(base_color, y, self.pixel_size);

                    // Calculate 2D barrel distortion for this pixel
                    let (x_offset, y_offset) = if self.enable_distortion {
                        Self::calculate_barrel_distortion(x, y, self.width, self.height)
                    } else {
                        (0.0, 0.0)
                    };

                    let center_x = rect.min.x + x as f32 * self.pixel_size + x_offset;
                    let center_y = rect.min.y + y as f32 * self.pixel_size + y_offset;

                    // Draw exponential decay glow in all directions
                    let num_glow_steps = 8;
                    let max_glow_distance = self.pixel_size * 0.8;

                    for step in 1..=num_glow_steps {
                        let distance = (step as f32 / num_glow_steps as f32) * max_glow_distance;

                        // Exponential decay: alpha = e^(-k*distance)
                        let decay_rate = 3.0;
                        let normalized_distance = distance / max_glow_distance;
                        let alpha = (-decay_rate * normalized_distance).exp();

                        let glow_alpha = (alpha * 100.0) as u8;
                        let glow_color = egui::Color32::from_rgba_unmultiplied(
                            color.r(),
                            color.g(),
                            color.b(),
                            glow_alpha/2,
                        );

                        let glow_size = self.pixel_size + distance * 2.0;
                        let glow_rect = egui::Rect::from_center_size(
                            egui::pos2(center_x + self.pixel_size / 2.0, center_y + self.pixel_size / 2.0),
                            egui::vec2(glow_size, glow_size),
                        );
                        painter.rect_filled(glow_rect, self.pixel_size * 0.3, glow_color);
                    }
                }
            }
        }

        // Third pass: Draw all lit pixels on top
        for y in 0..self.height {
            for x in 0..self.width {
                let value = self.pixels[y * self.width + x];
                if value == 0 {
                    continue; // Skip black pixels
                }

                let palette_idx = Self::greyscale_to_palette_index(value);
                let base_color = GAMEBOY_PALETTE[palette_idx];
                let color = Self::apply_crt_effect(base_color, y, self.pixel_size);

                // Calculate 2D barrel distortion for this pixel
                let (x_offset, y_offset) = if self.enable_distortion {
                    Self::calculate_barrel_distortion(x, y, self.width, self.height)
                } else {
                    (0.0, 0.0)
                };

                let center_x = rect.min.x + x as f32 * self.pixel_size + x_offset;
                let center_y = rect.min.y + y as f32 * self.pixel_size + y_offset;

                // Draw lit pixel
                let pixel_rect = egui::Rect::from_min_size(
                    egui::pos2(center_x, center_y),
                    egui::vec2(self.pixel_size * 0.95, self.pixel_size * 0.95),
                );
                painter.rect_filled(pixel_rect, 1.0, color);
            }
        }

        // Draw horizontal scanlines overlay with distortion
        for y in 0..self.height {
            if y % 2 == 0 {
                // Draw scanline in segments to follow the curve
                for x in 0..self.width {
                    let (x_offset, y_offset) = Self::calculate_barrel_distortion(x, y, self.width, self.height);
                    let scanline_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            rect.min.x + x as f32 * self.pixel_size + x_offset,
                            rect.min.y + y as f32 * self.pixel_size + y_offset,
                        ),
                        egui::vec2(self.pixel_size, self.pixel_size * 0.5),
                    );
                    painter.rect_filled(
                        scanline_rect,
                        0.0,
                        egui::Color32::from_black_alpha(20),
                    );
                }
            }
        }

        // Draw subtle screen border/bezel effect
        let border_color = egui::Color32::from_black_alpha(40);
        painter.rect_stroke(rect, 2.0, egui::Stroke::new(2.0, border_color));

        // Inner glow/reflection effect (subtle)
        let glow_rect = rect.shrink(4.0);
        painter.rect_stroke(
            glow_rect,
            1.0,
            egui::Stroke::new(1.0, egui::Color32::from_white_alpha(15)),
        );
    }
}
