use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Div;
use std::ops::DivAssign;
use std::ops::Mul;
use std::ops::MulAssign;
use std::ops::Sub;
use std::ops::SubAssign;

macro_rules! gen_struct2 {
    ($name:ident, $field1:ident, $field2:ident) => {
        #[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
        pub struct $name<T> {
            pub $field1: T,
            pub $field2: T,
        }

        impl<T> $name<T> {
            pub fn new($field1: T, $field2: T) -> Self {
                Self { $field1, $field2 }
            }
        }

        impl<T: Add<Output = T>> Add for $name<T> {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                Self {
                    $field1: self.$field1 + rhs.$field1,
                    $field2: self.$field2 + rhs.$field2,
                }
            }
        }

        impl<T: Add<Output = T> + Copy> Add<T> for $name<T> {
            type Output = Self;

            fn add(self, rhs: T) -> Self::Output {
                Self {
                    $field1: self.$field1 + rhs,
                    $field2: self.$field2 + rhs,
                }
            }
        }

        impl<T: AddAssign> AddAssign for $name<T> {
            fn add_assign(&mut self, rhs: Self) {
                self.$field1 += rhs.$field1;
                self.$field2 += rhs.$field2;
            }
        }

        impl<T: AddAssign + Copy> AddAssign<T> for $name<T> {
            fn add_assign(&mut self, rhs: T) {
                self.$field1 += rhs;
                self.$field2 += rhs;
            }
        }

        impl<T: Sub<Output = T>> Sub for $name<T> {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                Self {
                    $field1: self.$field1 - rhs.$field1,
                    $field2: self.$field2 - rhs.$field2,
                }
            }
        }

        impl<T: Sub<Output = T> + Copy> Sub<T> for $name<T> {
            type Output = Self;

            fn sub(self, rhs: T) -> Self::Output {
                Self {
                    $field1: self.$field1 - rhs,
                    $field2: self.$field2 - rhs,
                }
            }
        }

        impl<T: SubAssign> SubAssign for $name<T> {
            fn sub_assign(&mut self, rhs: Self) {
                self.$field1 -= rhs.$field1;
                self.$field2 -= rhs.$field2;
            }
        }

        impl<T: SubAssign + Copy> SubAssign<T> for $name<T> {
            fn sub_assign(&mut self, rhs: T) {
                self.$field1 -= rhs;
                self.$field2 -= rhs;
            }
        }

        impl<T: Mul<Output = T> + Copy> Mul<T> for $name<T> {
            type Output = Self;

            fn mul(self, rhs: T) -> Self::Output {
                Self {
                    $field1: self.$field1 * rhs,
                    $field2: self.$field2 * rhs,
                }
            }
        }

        impl<T: MulAssign + Copy> MulAssign<T> for $name<T> {
            fn mul_assign(&mut self, rhs: T) {
                self.$field1 *= rhs;
                self.$field2 *= rhs;
            }
        }

        impl<T: Div<Output = T> + Copy> Div<T> for $name<T> {
            type Output = Self;

            fn div(self, rhs: T) -> Self::Output {
                Self {
                    $field1: self.$field1 / rhs,
                    $field2: self.$field2 / rhs,
                }
            }
        }

        impl<T: DivAssign + Copy> DivAssign<T> for $name<T> {
            fn div_assign(&mut self, rhs: T) {
                self.$field1 /= rhs;
                self.$field2 /= rhs;
            }
        }
    };
}

gen_struct2!(Vec2, x, y);

pub type Vec2f = Vec2<f32>;
pub type Vec2i = Vec2<i32>;

gen_struct2!(Size2, w, h);

pub type Size2i = Size2<i32>;

#[cfg(test)]
mod tests {
    use super::*;

    gen_struct2!(Base2, a, b);

    #[test]
    fn base2_add_self() {
        let a = Base2::new(1, 2);
        let b = Base2::new(3, 4);
        assert_eq!(Base2::new(4, 6), a + b);
    }

    #[test]
    fn base2_add_t() {
        let a = Base2::new(1, 2);
        let b = 3;
        assert_eq!(Base2::new(4, 5), a + b);
    }

    #[test]
    fn base2_add_assign_self() {
        let mut a = Base2::new(1, 2);
        a += Base2::new(3, 4);
        assert_eq!(Base2::new(4, 6), a);
    }

    #[test]
    fn base2_add_assign_t() {
        let mut a = Base2::new(1, 2);
        a += 3;
        assert_eq!(Base2::new(4, 5), a);
    }

    #[test]
    fn base2_sub_self() {
        let a = Base2::new(1, 2);
        let b = Base2::new(3, 4);
        assert_eq!(Base2::new(-2, -2), a - b);
    }

    #[test]
    fn base2_sub_t() {
        let a = Base2::new(1, 2);
        let b = 3;
        assert_eq!(Base2::new(-2, -1), a - b);
    }

    #[test]
    fn base2_sub_assign_self() {
        let mut a = Base2::new(1, 2);
        a -= Base2::new(3, 4);
        assert_eq!(Base2::new(-2, -2), a);
    }

    #[test]
    fn base2_sub_assign_t() {
        let mut a = Base2::new(1, 2);
        a -= 3;
        assert_eq!(Base2::new(-2, -1), a);
    }

    #[test]
    fn base2_mul_t() {
        let a = Base2::new(1, 2);
        let b = 3;
        assert_eq!(Base2::new(3, 6), a * b);
    }

    #[test]
    fn base2_mul_assign_t() {
        let mut a = Base2::new(1, 2);
        a *= 3;
        assert_eq!(Base2::new(3, 6), a);
    }

    #[test]
    fn base2_div_t() {
        let a = Base2::new(6, 9);
        let b = 3;
        assert_eq!(Base2::new(2, 3), a / b);
    }

    #[test]
    fn base2_div_assign_t() {
        let mut a = Base2::new(6, 9);
        a /= 3;
        assert_eq!(Base2::new(2, 3), a);
    }
}
