fn main() {
    println!("=== 문제 1: FizzBuzz ===");
    fizzbuzz();

    println!("\n=== 문제 2: 피보나치 ===");
    for i in 0..10 {
        println!("fibonacci({}) = {}", i, fibonacci(i));
    }

    println!("\n=== 문제 3: 온도 변환 ===");
    let celsius = 100.0;
    let fahrenheit = 32.0;
    println!("{}°C = {}°F", celsius, celsius_to_fahrenheit(celsius));
    println!("{}°F = {}°C", fahrenheit, fahrenheit_to_celsius(fahrenheit));
}

fn fizzbuzz() {
    for n in 1..=30 {
        match (n % 3, n % 5) {
            (0, 0) => println!("FizzBuzz"),
            (0, _) => println!("Fizz"),
            (_, 0) => println!("Buzz"),
            _ => println!("{}", n),
        }
    }
}

fn fibonacci(n: u32) -> u64 {
    if n == 0 { return 0; }
    if n == 1 { return 1; }

    let mut prev = 0u64;
    let mut curr = 1u64;
    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    curr
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
