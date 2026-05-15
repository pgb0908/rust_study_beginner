# Day 6 — 제네릭 (Generics) + 에러 처리

**학습 시간**: 2~3시간  
**전제**: Day 5 완료

---

## 학습 목표

- 제네릭 함수와 구조체를 Trait bound와 함께 정의할 수 있다
- C++ template과 Rust generic의 차이(단형화 vs 코드 중복, 에러 메시지 품질)를 설명할 수 있다
- `Option<T>`로 null 없는 코드를 작성할 수 있다
- `Result<T, E>`와 `?` 연산자로 에러를 전파할 수 있다

---

## 1. 제네릭 (Generics)

```rust
// 제네릭 함수 — PartialOrd Trait이 있어야 비교 가능
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("최댓값: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("최댓값: {}", largest(&chars));
}
```

> **C++ 비교**: C++ template은 어떤 타입이든 쓸 수 있고 컴파일 에러가 내부에서 발생해 추적이 어렵다. Rust generic은 Trait bound가 필수이므로 "이 타입은 비교 가능해야 한다"는 제약이 명시되고 에러 메시지가 훨씬 명확하다.

---

## 2. 제네릭 구조체

```rust
#[derive(Debug)]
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
}
```

---

## 3. Option<T> — null 없는 세계

Rust에는 `null`이 없다. 대신 `Option<T>`을 사용한다.

```rust
enum Option<T> {
    Some(T),  // 값이 있다
    None,     // 값이 없다
}
```

```rust
fn find_first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 { return Some(n); }
    }
    None  // 없으면 None
}

fn main() {
    let nums = vec![1, 3, 5, 4, 7];

    match find_first_even(&nums) {
        Some(n) => println!("첫 짝수: {}", n),
        None => println!("짝수 없음"),
    }

    // 간편한 메서드들
    let result = find_first_even(&nums);
    println!("{}", result.unwrap());              // Some이면 값 반환, None이면 panic
    println!("{}", result.unwrap_or(0));          // None이면 기본값
    println!("{}", result.unwrap_or_else(|| -1)); // None이면 클로저 실행
    println!("{:?}", result.map(|n| n * 2));      // Some이면 변환, None이면 None
    
    if let Some(n) = result {  // if let — match의 간편 버전
        println!("짝수 찾음: {}", n);
    }
}
```

> **C++ 비교**: C++17의 `std::optional<T>`과 동일한 개념. 차이는 Rust에서 `Option`을 처리하지 않으면 컴파일 에러가 나거나 `unwrap()` 패닉이 명시적으로 남는다.

---

## 4. Result<T, E> — 에러 처리

```rust
enum Result<T, E> {
    Ok(T),   // 성공, 값 T를 가짐
    Err(E),  // 실패, 에러 E를 가짐
}
```

```rust
use std::num::ParseIntError;

fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n = s.parse::<i32>()?;  // 실패하면 즉시 Err 반환
    Ok(n * 2)
}

fn main() {
    match parse_and_double("5") {
        Ok(n) => println!("결과: {}", n),   // 10
        Err(e) => println!("에러: {}", e),
    }

    match parse_and_double("abc") {
        Ok(n) => println!("결과: {}", n),
        Err(e) => println!("에러: {}", e),  // 파싱 실패
    }
}
```

> **C++ 비교**: C++ 예외(`try`/`catch`)는 숨겨진 제어 흐름이다. 함수 시그니처만 보면 예외를 던지는지 알 수 없다. Rust `Result`는 반환 타입에 에러 가능성이 명시되고, 처리하지 않으면 컴파일 경고가 난다.

---

## 5. ? 연산자 — 에러 전파

`?`는 `Result`가 `Err`이면 즉시 현재 함수를 `Err`로 반환한다.

```rust
use std::fs;
use std::io;

fn read_username(path: &str) -> Result<String, io::Error> {
    let content = fs::read_to_string(path)?;  // 실패 시 즉시 반환
    let username = content.lines().next()
        .ok_or(io::Error::new(io::ErrorKind::Other, "빈 파일"))?;
    Ok(username.to_string())
}
```

`?` 없이 쓰면 이렇게 된다:

```rust
fn read_username_verbose(path: &str) -> Result<String, io::Error> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => return Err(e),  // ? 가 이것을 한다
    };
    // ...
}
```

---

## 6. 커스텀 에러 타입

```rust
use std::fmt;

#[derive(Debug)]
enum AppError {
    ParseError(String),
    NotFound(String),
    Overflow,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::ParseError(s) => write!(f, "파싱 에러: {}", s),
            AppError::NotFound(s) => write!(f, "찾을 수 없음: {}", s),
            AppError::Overflow => write!(f, "오버플로우"),
        }
    }
}

fn risky_operation(n: i32) -> Result<i32, AppError> {
    if n < 0 { return Err(AppError::ParseError("음수 불가".to_string())); }
    if n > 1000 { return Err(AppError::Overflow); }
    Ok(n * 2)
}
```

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: 제네릭 스택
`Stack<T>` 구조체를 구현하세요: `push`, `pop`, `peek`, `is_empty`, `size`.  
`T: Debug`일 때 스택 내용을 출력하는 `display` 메서드도 추가하세요.

### 문제 2: Option 체이닝
정수 배열에서 첫 번째 양수를 찾아 그 제곱근을 반환하는 `first_positive_sqrt(nums: &[f64]) -> Option<f64>`를 작성하세요.  
`Option`의 `find`, `filter`, `map` 메서드를 연결해서 구현하세요.

### 문제 3: Result 에러 전파
문자열을 받아 정수로 파싱하고, 0으로 나누기를 방지하며 100을 나누는 `safe_divide_100(s: &str) -> Result<i32, String>`을 작성하세요.  
`?` 연산자를 사용해 에러를 전파하세요.

---

## 핵심 체크리스트

- [ ] Trait bound가 없는 제네릭이 왜 컴파일 에러인지 설명할 수 있다
- [ ] `Option::unwrap()`이 위험한 이유와 안전한 대안을 말할 수 있다
- [ ] `?` 연산자가 내부적으로 하는 일을 match 코드로 펼쳐서 설명할 수 있다
- [ ] C++ 예외 vs Rust Result의 장단점을 비교할 수 있다
