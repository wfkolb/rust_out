# Rust_out

A retro Game Boy-style breakout game built with Rust and egui, featuring authentic CRT display effects.

Author notes:
Built as an experiment to see how rust GUI's can be leveraged for game dev. This runs very very poorly. I might be able to optimize further by implementing some matrix math, but dumping to a 2d image and manipulating that tanks the fps to unplayable levels. I'll probably leave this repo idle for the time being but I'm a fan of imgui in c++ and egui seems like pretty comparable in rust.

If you want the game to run at full 60fps you need to disable the screen warping and pixel glow. These effects are done in a lazy manner (zero optimization or math thought). 

## Controls

### Gameplay
- **Arrow Left** or **A** - Move paddle left
- **Arrow Right** or **D** - Move paddle right
- **Space** - Launch ball / Restart game

### Visual Effects
- **F1** - Toggle screen warping/distortion effect (CRT curvature)
- **F2** - Toggle pixel glow effect

## Features

- **Game Boy Palette**: Authentic 4-color green palette
- **CRT Effects**:
  - Pincushion distortion for screen curvature
  - Scanline overlay
  - Pixel glow with exponential decay
- **Custom Pixel Font**: 3x5 bitmap font for in-game text
- **Smooth Physics**: Sub-pixel ball and paddle movement

## Building

```bash
cargo run --release
```

## Game Mechanics

- **Lives**: Start with 3 lives
- **Scoring**: 10 points per brick destroyed
- **Win Condition**: Destroy all bricks
- **Lose Condition**: Lose all 3 lives

The ball speed and angle changes based on where it hits the paddle, allowing for strategic gameplay.
