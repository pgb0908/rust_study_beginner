use std::fmt;

fn main() {
    println!("=== 문제 1: 도형 계산기 ===");
    shape_calculator();

    println!("\n=== 문제 2: Display 구현 ===");
    let p = Point { x: 3.0, y: 4.0 };
    println!("{}", p); // "(3, 4)" 형태로 출력되어야 함

    println!("\n=== 문제 3: 외부 타입에 Trait 추가 ===");
    let n: i32 = 42;
    let f: f64 = 3.14;
    println!("{}", n.describe()); // "정수 42"
    println!("{}", f.describe()); // "부동소수 3.14"
}

// === 문제 1 ===

// TODO: Area trait 정의 (area(&self) -> f64 메서드)
trait Area {
    todo!() // 이 줄을 수정하세요
}

// TODO: Shape enum 정의
// Circle(f64), Rectangle(f64, f64), Triangle(f64, f64) 포함
enum Shape {
    // TODO
}

// TODO: Shape에 Area trait 구현
impl Area for Shape {
    fn area(&self) -> f64 {
        todo!()
    }
}

fn shape_calculator() {
    // TODO: Vec<Box<dyn Area>>에 Circle, Rectangle, Triangle을 넣고
    // 각각의 넓이를 출력하세요
    let shapes: Vec<Box<dyn Area>> = vec![
        // Box::new(Shape::Circle(5.0)),
        // Box::new(Shape::Rectangle(4.0, 6.0)),
        // Box::new(Shape::Triangle(3.0, 8.0)),
    ];
    for shape in &shapes {
        println!("넓이: {:.2}", shape.area());
    }
}

// === 문제 2 ===

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

// TODO: Point에 Display trait 구현
// "(x, y)" 형태로 출력
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// === 문제 3 ===

// TODO: Describable trait 정의 (describe(&self) -> String)
trait Describable {
    todo!()
}

// TODO: i32에 Describable 구현 ("정수 N" 형태)
impl Describable for i32 {
    todo!()
}

// TODO: f64에 Describable 구현 ("부동소수 N" 형태)
impl Describable for f64 {
    todo!()
}
