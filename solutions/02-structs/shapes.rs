// rustc solutions/02-structs/shapes.rs && ./shapes

enum Shape {
    Circle { r: f64 },
    Rectangle { w: f64, h: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { r } => std::f64::consts::PI * r * r,
            Shape::Rectangle { w, h } => w * h,
        }
    }
}

fn main() {
    let c = Shape::Circle { r: 2.0 };
    assert!((c.area() - 12.566).abs() < 0.01);
    println!("02-structs solutions OK");
}
