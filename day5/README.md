# Day 5 — 구조체 (Struct) + 트레이트 (Trait)

**학습 시간**: 2~3시간  
**전제**: Day 2~4 완료

---

## 학습 목표

- `struct`와 `impl`로 데이터와 동작을 묶는 방법을 안다
- `trait`을 정의하고 여러 타입에 구현할 수 있다
- Trait이 C++의 가상 함수(virtual function)와 무엇이 다른지 설명할 수 있다
- `derive` 매크로로 자동 구현을 활용할 수 있다

---

## 1. 구조체 (Struct)

```rust
// 구조체 정의
struct Rectangle {
    width: f64,
    height: f64,
}

// 메서드 구현
impl Rectangle {
    // 연관 함수 (associated function) — self 없음, C++의 static 메서드
    fn new(width: f64, height: f64) -> Rectangle {
        Rectangle { width, height }  // 필드명과 변수명이 같으면 생략 가능
    }

    // 메서드 — &self (불변 참조)
    fn area(&self) -> f64 {
        self.width * self.height
    }

    // 메서드 — &mut self (가변 참조)
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }

    // 메서드 — self (소유권 소비, 드물게 사용)
    fn into_square(self) -> Rectangle {
        let side = self.width.min(self.height);
        Rectangle::new(side, side)
    }
}
```

> **C++ 비교**: Rust의 `struct` + `impl`은 C++의 `class`와 동일한 역할. 차이점:
> - Rust는 상속이 없다 (Trait으로 대신한다)
> - Rust는 접근 제어가 `pub` 키워드로 모듈 단위 (private이 기본값)
> - `self`, `&self`, `&mut self`가 명시적이다

---

## 2. derive 매크로

자주 필요한 트레이트를 자동으로 구현해준다.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p1 = Point { x: 1.0, y: 2.0 };
    let p2 = p1.clone();          // Clone 덕분
    println!("{:?}", p1);         // Debug 덕분: Point { x: 1.0, y: 2.0 }
    println!("{:#?}", p1);        // 예쁘게 출력
    println!("{}", p1 == p2);     // PartialEq 덕분: true
}
```

---

## 3. 열거형 (Enum) + 패턴 매칭

Rust의 `enum`은 C++의 enum보다 강력하다 — 각 변형이 데이터를 담을 수 있다.

```rust
#[derive(Debug)]
enum Shape {
    Circle(f64),              // 반지름
    Rectangle(f64, f64),      // 너비, 높이
    Triangle { base: f64, height: f64 }, // 이름 있는 필드
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }
}
```

> **C++ 비교**: C++17의 `std::variant` + `std::visit`과 유사하지만 훨씬 문법이 깔끔하다.

---

## 4. Trait (트레이트)

여러 타입이 공유하는 동작의 집합.

```rust
trait Speak {
    fn speak(&self) -> String;  // 구현 없는 메서드 (필수 구현)

    // 기본 구현이 있는 메서드 (선택적 오버라이드)
    fn introduce(&self) -> String {
        format!("나는 {}라고 합니다.", self.speak())
    }
}

struct Dog { name: String }
struct Cat { name: String }

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{}: 멍멍!", self.name)
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{}: 야옹~", self.name)
    }
    // introduce는 기본 구현 사용
}
```

> **C++ 비교**:
> - C++ 순수 가상 함수 = Rust trait의 구현 없는 메서드
> - C++ 가상 함수 (기본 구현) = Rust trait의 기본 구현 메서드
> - **핵심 차이**: Rust trait은 기존 타입에 **외부에서 추가**할 수 있다. C++에서 `std::string`에 새 가상 함수를 추가하려면 상속이 필요하다. Rust는 그냥 `impl MyTrait for String`을 쓴다.

---

## 5. Trait을 타입으로 사용

### 정적 디스패치 (Trait Bound)

컴파일 타임에 구체 타입이 결정된다. 성능 최적화됨.

```rust
fn make_speak<T: Speak>(animal: &T) {
    println!("{}", animal.speak());
}

// 또는 where 절
fn make_speak<T>(animal: &T) where T: Speak {
    println!("{}", animal.speak());
}
```

### 동적 디스패치 (Trait Object)

런타임에 구체 타입이 결정된다. 유연하지만 가상 함수 호출 비용.

```rust
fn make_speak_dyn(animal: &dyn Speak) {
    println!("{}", animal.speak());
}

fn main() {
    let animals: Vec<Box<dyn Speak>> = vec![
        Box::new(Dog { name: String::from("멍멍이") }),
        Box::new(Cat { name: String::from("냥이") }),
    ];
    for a in &animals {
        make_speak_dyn(a.as_ref());
    }
}
```

> **C++ 비교**:
> - Trait Bound = C++ 템플릿 (정적 다형성)
> - `dyn Trait` = C++ 가상 함수/포인터 (동적 다형성)

---

## 6. 표준 라이브러리 주요 Trait

| Trait | 의미 | C++ 대응 |
|-------|------|----------|
| `Debug` | `{:?}` 출력 | `operator<<` (간단버전) |
| `Display` | `{}` 출력 | `operator<<` |
| `Clone` | 명시적 깊은 복사 | 복사 생성자 |
| `Copy` | 암묵적 비트 복사 | trivially copyable |
| `PartialEq` | `==`, `!=` 비교 | `operator==` |
| `PartialOrd` | `<`, `>`, `<=`, `>=` | `operator<` |
| `Iterator` | 이터레이터 | `begin()`/`end()` |
| `From`/`Into` | 타입 변환 | 변환 생성자/연산자 |

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: 도형 계산기
`Circle`, `Rectangle`, `Triangle`을 담는 `Shape` enum과 `Area` trait을 정의하고,  
`Vec<Box<dyn Area>>`에 다형성으로 넣어 각 넓이를 출력하세요.

### 문제 2: Display 구현
`Point { x: f64, y: f64 }` 구조체에 `Display` trait을 구현해서 `(x, y)` 형태로 출력하세요.  
(`use std::fmt;` 필요)

### 문제 3 (도전): 외부 타입에 Trait 추가
`i32`와 `f64`에 `Describable` trait을 구현해서 "정수 42" / "부동소수 3.14" 형식으로 출력하세요.

---

## 핵심 체크리스트

- [ ] `&self`, `&mut self`, `self` 중 언제 어떤 것을 쓸지 즉시 판단할 수 있다
- [ ] Trait bound(정적)와 dyn Trait(동적)의 성능 차이를 설명할 수 있다
- [ ] Rust trait이 C++ 가상 함수보다 유연한 이유(외부 구현 가능)를 설명할 수 있다
- [ ] `#[derive(Debug, Clone, PartialEq)]`가 무엇을 자동 생성하는지 알고 있다
