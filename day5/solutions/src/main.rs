use std::fmt;

fn main() {
    println!("=== 문제 1: 도형 계산기 ===");
    shape_calculator();

    println!("\n=== 문제 2: Display 구현 ===");
    let p = Point { x: 3.0, y: 4.0 };
    println!("{}", p);

    println!("\n=== 문제 3: 외부 타입에 Trait 추가 ===");
    let n: i32 = 42;
    let f: f64 = 3.14;
    println!("{}", n.describe());
    println!("{}", f.describe());
}

trait Area {
    fn area(&self) -> f64;
}

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64),
}

impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(base, height) => 0.5 * base * height,
        }
    }
}

fn shape_calculator() {
    let shapes: Vec<Box<dyn Area>> = vec![
        Box::new(Shape::Circle(5.0)),
        Box::new(Shape::Rectangle(4.0, 6.0)),
        Box::new(Shape::Triangle(3.0, 8.0)),
    ];
    for shape in &shapes {
        println!("넓이: {:.2}", shape.area());
    }
}

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

trait Describable {
    fn describe(&self) -> String;
}

impl Describable for i32 {
    fn describe(&self) -> String {
        format!("정수 {}", self)
    }
}

impl Describable for f64 {
    fn describe(&self) -> String {
        format!("부동소수 {}", self)
    }
}
