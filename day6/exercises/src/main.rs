use std::fmt;

fn main() {
    println!("=== 문제 1: 제네릭 스택 ===");
    let mut stack: Stack<i32> = Stack::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);
    stack.display();                          // [1, 2, 3] (아래가 바닥)
    println!("peek: {:?}", stack.peek());     // Some(3)
    println!("pop: {:?}", stack.pop());       // Some(3)
    println!("size: {}", stack.size());       // 2
    println!("is_empty: {}", stack.is_empty()); // false

    println!("\n=== 문제 2: Option 체이닝 ===");
    let nums = vec![-3.0, -1.0, 4.0, 9.0, 16.0];
    match first_positive_sqrt(&nums) {
        Some(s) => println!("첫 양수의 제곱근: {:.2}", s), // 2.00
        None => println!("양수 없음"),
    }

    println!("\n=== 문제 3: Result 에러 전파 ===");
    println!("{:?}", safe_divide_100("4"));   // Ok(25)
    println!("{:?}", safe_divide_100("0"));   // Err("0으로 나누기 불가")
    println!("{:?}", safe_divide_100("abc")); // Err("파싱 실패: ...")
}

// === 문제 1: 제네릭 스택 ===

struct Stack<T> {
    // TODO: 내부 데이터 저장소
    todo!()
}

impl<T> Stack<T> {
    fn new() -> Self {
        todo!()
    }

    fn push(&mut self, item: T) {
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    fn peek(&self) -> Option<&T> {
        todo!()
    }

    fn is_empty(&self) -> bool {
        todo!()
    }

    fn size(&self) -> usize {
        todo!()
    }
}

impl<T: fmt::Debug> Stack<T> {
    fn display(&self) {
        // TODO: 스택 내용을 "[1, 2, 3]" 형태로 출력
        todo!()
    }
}

// === 문제 2: Option 체이닝 ===

fn first_positive_sqrt(nums: &[f64]) -> Option<f64> {
    // TODO: 첫 번째 양수를 찾아 그 제곱근을 반환
    // nums.iter().find(...)?.map(...) 체이닝 사용
    todo!()
}

// === 문제 3: Result 에러 전파 ===

fn safe_divide_100(s: &str) -> Result<i32, String> {
    // TODO:
    // 1. s를 i32로 파싱 (실패시 "파싱 실패: {에러}" 형태의 Err 반환)
    // 2. 파싱된 값이 0이면 "0으로 나누기 불가" Err 반환
    // 3. 100 / n을 Ok로 반환
    // 힌트: s.parse::<i32>().map_err(|e| format!("파싱 실패: {}", e))?
    todo!()
}
