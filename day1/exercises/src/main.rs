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
    // TODO: 1부터 30까지 반복하면서
    // 3과 5의 공배수이면 "FizzBuzz"
    // 3의 배수이면 "Fizz"
    // 5의 배수이면 "Buzz"
    // 그 외는 숫자 출력
    // 힌트: match (n % 3, n % 5) { ... } 형태를 사용해보세요
    for n in 1..=30 {
        // TODO: match 표현식으로 구현
        match (n%3, n%5) {
            (0, 0) => println!("FizzBuzz"),
            (0, _)=> println!("Fizz"),
            (_, 0) => println!("Buzz"),
            _ => (),
        }
    }
}

fn fibonacci(n: u32) -> u64 {
    // TODO: n번째 피보나치 수를 반환
    // fibonacci(0) = 0, fibonacci(1) = 1, fibonacci(2) = 1, fibonacci(3) = 2 ...
    // 재귀 금지! 반복문 사용
    if n <= 0 { return 0}
    if n == 1 { return 1}

    let mut a = 0;
    let mut b = 1;

    for _ in 2..=n {
        let c = a + b;
        a = b;
        b = c;
    }

    return b;
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    // TODO: 섭씨 → 화씨 변환 공식: F = C * 9/5 + 32
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    // TODO: 화씨 → 섭씨 변환 공식: C = (F - 32) * 5/9
    (f - 32.0) * 5.0/9.0
}
