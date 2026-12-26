use nalgebra::{Point2, Vector2};

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Bounds {
    pub fn from_xywh(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn centre(&self) -> Point2<f64> {
        Point2::new(
            f64::from(self.left + self.right) * 0.5,
            f64::from(self.top + self.bottom) * 0.5,
        )
    }
}

/// Construct a vertical line using a nalgebra point and direction vector.
pub fn vertical_line(
    x: i32,
    top: i32,
    bottom: i32,
) -> (Point2<f64>, Point2<f64>) {
    let origin = Point2::new(f64::from(x), f64::from(top));
    let direction = Vector2::new(0.0, 1.0);
    let end = origin + direction * f64::from(bottom - top);
    (origin, end)
}

/// Construct a horizontal line using a nalgebra point and direction vector.
pub fn horizontal_line(
    y: i32,
    left: i32,
    right: i32,
) -> (Point2<f64>, Point2<f64>) {
    let origin = Point2::new(f64::from(left), f64::from(y));
    let direction = Vector2::new(1.0, 0.0);
    let end = origin + direction * f64::from(right - left);
    (origin, end)
}
