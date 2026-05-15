# Day 1 — 환경 설정 + Rust 기본 문법

**학습 시간**: 2~3시간  
**전제**: C/C++ 기본 문법 이해

---

## 학습 목표

- Rust 툴체인(rustup, cargo)을 설치하고 첫 프로그램을 실행한다
- 변수가 기본적으로 불변(immutable)인 이유를 설명할 수 있다
- `match`가 C의 `switch`보다 강력한 이유를 설명할 수 있다
- 기본 타입(정수, 부동소수, bool, char, tuple, array)을 사용할 수 있다

---

## 1. 환경 설정

```bash
# Rust 설치 (Linux/macOS)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 설치 확인
rustc --version
cargo --version

# 새 프로젝트 생성
cargo new hello_rust
cd hello_rust
cargo run
```

**Cargo 핵심 명령어**

| 명령어 | 역할 | C++ 대응 |
|--------|------|----------|
| `cargo new` | 프로젝트 생성 | cmake 프로젝트 초기화 |
| `cargo build` | 빌드 | `make` / `cmake --build` |
| `cargo run` | 빌드 + 실행 | `make && ./app` |
| `cargo check` | 컴파일 검사만 (빠름) | 링크 없이 컴파일만 |
| `cargo test` | 테스트 실행 | 테스트 프레임워크 실행 |

---

## 2. 변수와 불변성

```rust
fn main() {
    let x = 5;          // 불변 (immutable) — 기본값
    // x = 6;           // 컴파일 에러!

    let mut y = 5;      // 가변 (mutable) — 명시 필요
    y = 6;              // OK

    let z: i32 = 5;     // 타입 명시
    let w = 5_000_000;  // 숫자 가독성용 밑줄 허용
}
```

> **C++ 비교**: C++에서 기본은 mutable이고 `const`로 불변을 선언한다. Rust는 반대다 — 기본이 `const`이고 `mut`으로 가변을 선언한다. 이것이 Ownership 안전성의 첫 번째 토대다.

**Shadowing**: 같은 이름으로 재선언 가능 (타입도 바꿀 수 있다)

```rust
let x = 5;
let x = x + 1;      // 새 변수 x (shadowing)
let x = "hello";    // 타입도 변경 가능 — mut으로는 불가능
```

---

## 3. 기본 타입

```rust
// 정수
let a: i8  = 127;
let b: i32 = -2_147_483_648;   // C++ int
let c: u64 = 18_446_744_073_709_551_615;
let d: isize = 0;              // 포인터 크기 (C++ ptrdiff_t)
let e: usize = 0;              // 포인터 크기 (C++ size_t)

// 부동소수
let f: f32 = 3.14;
let g: f64 = 3.141592653589793; // 기본 부동소수 타입

// bool
let h: bool = true;

// char — Unicode 스칼라 값 (C++ char와 다름, 4바이트)
let i: char = '한';

// tuple — 서로 다른 타입 묶기
let tup: (i32, f64, bool) = (500, 6.4, true);
let (x, y, z) = tup;          // destructuring
println!("{}", tup.0);        // 인덱스 접근

// array — 고정 크기 (C++ std::array)
let arr: [i32; 5] = [1, 2, 3, 4, 5];
let zeros = [0; 10];          // [0, 0, 0, ..., 0] — 10개
println!("{}", arr[0]);
```

---

## 4. 함수

```rust
fn add(x: i32, y: i32) -> i32 {
    x + y  // 세미콜론 없음 = 이 값을 반환 (return 생략 가능)
}

fn no_return() {  // -> () 생략, 반환값 없음
    println!("hello");
}
```

> **C++ 비교**: Rust는 마지막 표현식이 세미콜론 없으면 자동 반환된다. `return`은 조기 반환에만 쓴다.

---

## 5. 제어 흐름

```rust
// if — 표현식이다 (값을 반환할 수 있다)
let number = 7;
let msg = if number > 5 { "크다" } else { "작다" };

// loop — 무한 루프, break로 값 반환 가능
let result = loop {
    let x = compute();
    if x > 100 { break x; }  // x를 반환
};

// while
let mut n = 0;
while n < 10 { n += 1; }

// for — Range 이터레이터
for i in 0..5 { println!("{}", i); }      // 0,1,2,3,4
for i in 0..=5 { println!("{}", i); }     // 0,1,2,3,4,5
for item in [1, 2, 3].iter() { println!("{}", item); }

// match — C switch보다 강력, 모든 케이스를 반드시 처리해야 함
let x = 3;
match x {
    1 => println!("하나"),
    2 | 3 => println!("둘 또는 셋"),   // 여러 패턴
    4..=6 => println!("4~6"),           // 범위
    _ => println!("그 외"),             // 와일드카드 (default)
}
```

> **C++ 비교**: `match`는 컴파일러가 모든 케이스를 다뤘는지 강제한다. C의 `switch`에서 `default` 없이 케이스를 빠뜨려도 컴파일이 된다. Rust는 안 된다.

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: FizzBuzz
1부터 30까지 출력. 3의 배수면 "Fizz", 5의 배수면 "Buzz", 둘 다면 "FizzBuzz".  
**조건**: `match`를 사용할 것.

### 문제 2: 피보나치
사용자 입력 없이, 피보나치 수열의 첫 10개 항을 출력하는 함수 `fibonacci(n: u32) -> u64`를 작성하세요.  
**조건**: 반복문(loop/for/while 중 선택)을 사용할 것. 재귀 금지.

### 문제 3: 섭씨 ↔ 화씨 변환
- `celsius_to_fahrenheit(c: f64) -> f64`
- `fahrenheit_to_celsius(f: f64) -> f64`  
두 함수를 작성하고 main에서 테스트하세요.

---

## 핵심 체크리스트

- [ ] `cargo new`, `cargo run`, `cargo check`를 실행해봤다
- [ ] `let`과 `let mut`의 차이를 설명할 수 있다
- [ ] `match`에서 모든 케이스를 처리하지 않으면 어떤 에러가 나는지 확인했다
- [ ] 세미콜론 유무에 따라 반환값이 달라지는 것을 실험했다
