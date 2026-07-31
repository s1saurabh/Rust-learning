// rustc solutions/03-traits/area.rs && ./area

trait Area {
    fn area(&self) -> f64;
}

struct Circle {
    r: f64,
}
struct Rectangle {
    w: f64,
    h: f64,
}

impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Area for Rectangle {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut best = list[0];
    for &item in list.iter().skip(1) {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    assert!((Circle { r: 1.0 }.area() - std::f64::consts::PI).abs() < 1e-9);
    assert_eq!(largest(&[1, 5, 3]), 5);
    println!("03-traits solutions OK");
}
