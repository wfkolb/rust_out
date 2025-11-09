use crate::game_widget::GameWidget;

// Input state passed to game controller
pub struct GameInput {
    pub left: bool,
    pub right: bool,
    pub space: bool,
}

// Breakout Game Controller - handles all game logic
pub struct BreakoutGame {
    width: usize,
    height: usize,

    // Paddle
    paddle_x: f32,
    paddle_width: usize,
    paddle_height: usize,
    paddle_speed: f32,

    // Ball
    ball_x: f32,
    ball_y: f32,
    ball_vx: f32,
    ball_vy: f32,
    pub ball_launched: bool,

    // Bricks (true = brick exists, false = destroyed)
    bricks: Vec<bool>,
    brick_rows: usize,
    brick_cols: usize,
    brick_width: usize,
    brick_height: usize,

    // Game state
    pub score: u32,
    pub lives: u32,
    pub game_over: bool,
}

impl BreakoutGame {
    pub fn new(width: usize, height: usize) -> Self {
        let brick_rows = 5;
        let brick_cols = 8;
        let brick_width = 6;
        let brick_height = 3;

        Self {
            width,
            height,
            paddle_x: (width / 2 - 6) as f32,
            paddle_width: 12,
            paddle_height: 2,
            paddle_speed: 1.5,
            ball_x: (width / 2) as f32,
            ball_y: (height - 10) as f32,
            ball_vx: 0.8,
            ball_vy: -0.8,
            ball_launched: false,
            bricks: vec![true; brick_rows * brick_cols],
            brick_rows,
            brick_cols,
            brick_width,
            brick_height,
            score: 0,
            lives: 3,
            game_over: false,
        }
    }

    pub fn update(&mut self, input: GameInput) {
        if self.game_over && input.space {
            // Restart game
            *self = Self::new(self.width, self.height);
            return;
        }

        if self.game_over {
            return;
        }

        // Move paddle
        if input.left {
            self.paddle_x -= self.paddle_speed;
        }
        if input.right {
            self.paddle_x += self.paddle_speed;
        }

        // Clamp paddle position
        self.paddle_x = self.paddle_x.max(0.0).min((self.width - self.paddle_width) as f32);

        // Launch ball
        if !self.ball_launched && input.space {
            self.ball_launched = true;
        }

        // Update ball
        if self.ball_launched {
            self.ball_x += self.ball_vx;
            self.ball_y += self.ball_vy;

            // Wall collisions
            if self.ball_x <= 0.0 || self.ball_x >= (self.width - 1) as f32 {
                self.ball_vx = -self.ball_vx;
                self.ball_x = self.ball_x.max(0.0).min((self.width - 1) as f32);
            }

            if self.ball_y <= 0.0 {
                self.ball_vy = -self.ball_vy;
                self.ball_y = 0.0;
            }

            // Paddle collision
            let ball_bottom = self.ball_y as usize;
            let paddle_top = self.height - self.paddle_height - 1;

            if ball_bottom >= paddle_top && ball_bottom < self.height {
                let ball_xi = self.ball_x as usize;
                let paddle_xi = self.paddle_x as usize;

                if ball_xi >= paddle_xi && ball_xi < paddle_xi + self.paddle_width {
                    self.ball_vy = -self.ball_vy.abs();
                    self.ball_y = (paddle_top - 1) as f32;

                    // Add some angle based on where the ball hits the paddle
                    let hit_pos = (self.ball_x - self.paddle_x) / self.paddle_width as f32;
                    self.ball_vx = (hit_pos - 0.5) * 1.5;
                }
            }

            // Ball fell off bottom
            if self.ball_y >= self.height as f32 {
                self.lives = self.lives.saturating_sub(1);
                if self.lives == 0 {
                    self.game_over = true;
                } else {
                    // Reset ball
                    self.ball_x = self.paddle_x + (self.paddle_width / 2) as f32;
                    self.ball_y = (self.height - self.paddle_height - 2) as f32;
                    self.ball_vx = 0.8;
                    self.ball_vy = -0.8;
                    self.ball_launched = false;
                }
            }

            // Brick collisions
            let ball_xi = self.ball_x as usize;
            let ball_yi = self.ball_y as usize;

            for row in 0..self.brick_rows {
                for col in 0..self.brick_cols {
                    let idx = row * self.brick_cols + col;
                    if !self.bricks[idx] {
                        continue;
                    }

                    let brick_x = col * (self.brick_width + 1) + 2;
                    let brick_y = row * (self.brick_height + 1) + 5;

                    if ball_xi >= brick_x && ball_xi < brick_x + self.brick_width
                        && ball_yi >= brick_y && ball_yi < brick_y + self.brick_height
                    {
                        self.bricks[idx] = false;
                        self.score += 10;
                        self.ball_vy = -self.ball_vy;

                        // Check if all bricks are destroyed
                        if self.bricks.iter().all(|&b| !b) {
                            self.game_over = true;
                        }
                    }
                }
            }
        } else {
            // Ball follows paddle before launch
            self.ball_x = self.paddle_x + (self.paddle_width / 2) as f32;
            self.ball_y = (self.height - self.paddle_height - 2) as f32;
        }
    }

    pub fn render(&self, widget: &mut GameWidget) {
        // Clear screen to darkest Game Boy color
        widget.clear(0);

        // Draw status bar at top
        widget.draw_text(2, 1, &format!("SC:{}", self.score), 200);
        widget.draw_text(36, 1, &format!("LV:{}", self.lives), 200);

        // Draw game state messages
        if self.game_over {
            widget.draw_text(10, 30, "GAME OVER", 255);
            widget.draw_text(6, 36, "PRESS SPACE", 200);
        } else if !self.ball_launched {
            widget.draw_text(6, 30, "PRESS SPACE", 200);
        }

        // Draw bricks with varying Game Boy shades (start lower to make room for stats)
        for row in 0..self.brick_rows {
            for col in 0..self.brick_cols {
                let idx = row * self.brick_cols + col;
                if self.bricks[idx] {
                    let x = col * (self.brick_width + 1) + 2;
                    let y = row * (self.brick_height + 1) + 8; // Moved down from 5 to 8

                    // Use different shades for different rows (Game Boy style)
                    let brightness = match row {
                        0 => 200,  // Light green
                        1 => 170,  // Medium-light green
                        2 => 140,  // Medium green
                        3 => 110,  // Medium-dark green
                        _ => 80,   // Dark green
                    };

                    widget.draw_rect(x, y, self.brick_width, self.brick_height, brightness);
                }
            }
        }

        // Draw paddle (lightest shade)
        let paddle_y = self.height - self.paddle_height - 1;
        widget.draw_rect(
            self.paddle_x as usize,
            paddle_y,
            self.paddle_width,
            self.paddle_height,
            255,  // Lightest Game Boy green
        );

        // Draw ball (lightest shade)
        widget.set_pixel(self.ball_x as usize, self.ball_y as usize, 255);
    }
}
