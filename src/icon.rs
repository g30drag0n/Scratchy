//! Draws the cat logo. `build.rs` compiles this file too, so it can only use `std`.

pub const INK: [u8; 3] = [0x5a, 0x3d, 0x52];
pub const PINK: [u8; 3] = [0xff, 0xd3, 0xdf];
pub const ROSE: [u8; 3] = [0xf2, 0x9d, 0xb6];
pub const CREAM: [u8; 3] = [0xff, 0xfb, 0xf5];

/// The shapes below are placed on a 64 x 64 grid and scaled to the requested size.
const GRID: f32 = 64.0;

type Point = (f32, f32);

enum Shape {
    /// Center, half size, corner radius.
    RoundRect(Point, Point, f32),
    /// Corners, and how far the rounded edge extends past them.
    Triangle([Point; 3], f32),
    /// Start, end, half thickness.
    Line(Point, Point, f32),
}

impl Shape {
    /// Distance from `(x, y)` to the edge in grid units; negative inside.
    fn distance(&self, x: f32, y: f32) -> f32 {
        match *self {
            Shape::RoundRect((cx, cy), (half_w, half_h), radius) => {
                let dx = (x - cx).abs() - half_w + radius;
                let dy = (y - cy).abs() - half_h + radius;
                dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
            }
            Shape::Triangle([a, b, c], radius) => {
                let side = |from: Point, to: Point, opposite: Point| {
                    let (ex, ey) = (to.0 - from.0, to.1 - from.1);
                    let cross = |px: f32, py: f32| ex * (py - from.1) - ey * (px - from.0);
                    -cross(x, y) * cross(opposite.0, opposite.1).signum() / ex.hypot(ey)
                };
                let outside = side(a, b, c).max(side(b, c, a)).max(side(c, a, b));
                if outside <= 0.0 {
                    return outside - radius;
                }
                let edges = [(a, b), (b, c), (c, a)];
                let nearest = edges.map(|(from, to)| distance_to_line(x, y, from, to));
                nearest.into_iter().fold(f32::INFINITY, f32::min) - radius
            }
            Shape::Line(from, to, half_thickness) => {
                distance_to_line(x, y, from, to) - half_thickness
            }
        }
    }

    /// How much of the pixel centered on `(x, y)` is covered, from 0 to 1.
    /// `scale` is the number of pixels per grid unit.
    fn coverage(&self, x: f32, y: f32, scale: f32) -> f32 {
        (0.5 - self.distance(x, y) * scale).clamp(0.0, 1.0)
    }
}

fn distance_to_line(x: f32, y: f32, from: Point, to: Point) -> f32 {
    let (ex, ey) = (to.0 - from.0, to.1 - from.1);
    let (px, py) = (x - from.0, y - from.1);
    let along = ((px * ex + py * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
    (px - along * ex).hypot(py - along * ey)
}

/// The cat as `size` x `size` RGBA pixels with a transparent background.
pub fn rgba(size: u32) -> Vec<u8> {
    use Shape::{Line, RoundRect, Triangle};
    // Painted back to front.
    let shapes = [
        // Ears: outline, fur, inside.
        (
            Triangle([(11.0, 32.0), (11.0, 7.0), (30.0, 20.0)], 4.0),
            INK,
        ),
        (
            Triangle([(53.0, 32.0), (53.0, 7.0), (34.0, 20.0)], 4.0),
            INK,
        ),
        (
            Triangle([(12.0, 32.0), (12.0, 9.0), (29.0, 21.0)], 2.0),
            PINK,
        ),
        (
            Triangle([(52.0, 32.0), (52.0, 9.0), (35.0, 21.0)], 2.0),
            PINK,
        ),
        (
            Triangle([(14.5, 24.0), (14.5, 14.0), (22.0, 20.0)], 1.0),
            ROSE,
        ),
        (
            Triangle([(49.5, 24.0), (49.5, 14.0), (42.0, 20.0)], 1.0),
            ROSE,
        ),
        // Head.
        (RoundRect((32.0, 39.0), (27.0, 22.0), 20.0), INK),
        (RoundRect((32.0, 39.0), (24.5, 19.5), 17.5), PINK),
        // Forehead stripes that double as claw marks.
        (Line((24.0, 22.0), (25.5, 28.0), 1.6), ROSE),
        (Line((32.0, 21.0), (32.0, 30.0), 1.6), ROSE),
        (Line((40.0, 22.0), (38.5, 28.0), 1.6), ROSE),
        // Cheeks, then whiskers.
        (RoundRect((17.0, 48.0), (4.0, 2.5), 2.5), ROSE),
        (RoundRect((47.0, 48.0), (4.0, 2.5), 2.5), ROSE),
        (Line((1.5, 38.0), (11.0, 40.0), 1.0), INK),
        (Line((1.5, 47.0), (11.0, 45.0), 1.0), INK),
        (Line((62.5, 38.0), (53.0, 40.0), 1.0), INK),
        (Line((62.5, 47.0), (53.0, 45.0), 1.0), INK),
        // Eyes with a sparkle, nose, mouth.
        (RoundRect((21.5, 39.0), (4.5, 5.5), 4.5), INK),
        (RoundRect((42.5, 39.0), (4.5, 5.5), 4.5), INK),
        (RoundRect((23.0, 36.5), (1.7, 1.7), 1.7), CREAM),
        (RoundRect((44.0, 36.5), (1.7, 1.7), 1.7), CREAM),
        (Line((32.0, 47.0), (32.0, 49.0), 1.0), INK),
        (Line((32.0, 49.0), (29.5, 51.5), 1.0), INK),
        (Line((29.5, 51.5), (26.5, 49.5), 1.0), INK),
        (Line((32.0, 49.0), (34.5, 51.5), 1.0), INK),
        (Line((34.5, 51.5), (37.5, 49.5), 1.0), INK),
        (RoundRect((32.0, 45.5), (3.0, 2.0), 1.8), INK),
    ];

    let scale = size as f32 / GRID;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut rgb, mut alpha) = ([0.0_f32; 3], 0.0_f32);
            for (shape, color) in &shapes {
                let top = shape.coverage((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale, scale);
                let combined = top + alpha * (1.0 - top);
                if combined > 0.0 {
                    for (channel, new) in rgb.iter_mut().zip(color) {
                        *channel =
                            (f32::from(*new) * top + *channel * alpha * (1.0 - top)) / combined;
                    }
                }
                alpha = combined;
            }
            pixels.extend(rgb.map(|channel| channel.round() as u8));
            pixels.push((alpha * 255.0).round() as u8);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_is_complete_with_a_clear_corner_and_solid_center() {
        for size in [16, 64, 256] {
            let pixels = rgba(size);
            assert_eq!(pixels.len(), (size * size * 4) as usize);
            assert_eq!(pixels[3], 0);
            let center = ((size / 2 * size + size / 2) * 4 + 3) as usize;
            assert_eq!(pixels[center], 255);
        }
    }
}
