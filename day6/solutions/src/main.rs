use std::fmt;

fn main() {
    println!("=== 문제 1: 제네릭 스택 ===");
    let mut stack: Stack<i32> = Stack::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);
    stack.display();
    println!("peek: {:?}", stack.peek());
    println!("pop: {:?}", stack.pop());
    println!("size: {}", stack.size());
    println!("is_empty: {}", stack.is_empty());

    println!("\n=== 문제 2: Option 체이닝 ===");
    let nums = vec![-3.0, -1.0, 4.0, 9.0, 16.0];
    match first_positive_sqrt(&nums) {
        Some(s) => println!("첫 양수의 제곱근: {:.2}", s),
        None => println!("양수 없음"),
    }

    println!("\n=== 문제 3: Result 에러 전파 ===");
    println!("{:?}", safe_divide_100("4"));
    println!("{:?}", safe_divide_100("0"));
    println!("{:?}", safe_divide_100("abc"));
}

struct Stack<T> {
    data: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { data: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.data.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn size(&self) -> usize {
        self.data.len()
    }
}

impl<T: fmt::Debug> Stack<T> {
    fn display(&self) {
        println!("{:?}", self.data);
    }
}

fn first_positive_sqrt(nums: &[f64]) -> Option<f64> {
    nums.iter()
        .find(|&&x| x > 0.0)
        .map(|&x| x.sqrt())
}

fn safe_divide_100(s: &str) -> Result<i32, String> {
    let n = s.parse::<i32>().map_err(|e| format!("파싱 실패: {}", e))?;
    if n == 0 {
        return Err("0으로 나누기 불가".to_string());
    }
    Ok(100 / n)
}
