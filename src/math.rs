use std::ops::Add;
use std::ops::Div;

#[derive(Debug, Default)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vec2<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Add<Output = T>> Add for Vec2<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x.add(rhs.x),
            y: self.y.add(rhs.y),
        }
    }
}

pub type Vec2f = Vec2<f32>;
pub type Vec2i = Vec2<i32>;

#[derive(Debug, Default)]
pub struct Size2D<T> {
    pub w: T,
    pub h: T,
}

impl<T: Div<Output = T> + Copy> Div<T> for Size2D<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self {
            w: self.w / rhs,
            h: self.h / rhs,
        }
    }
}

pub type Size2Di = Size2D<i32>;
