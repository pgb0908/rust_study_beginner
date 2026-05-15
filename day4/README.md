# Day 4 — 라이프타임 (Lifetime)

**학습 시간**: 2~3시간  
**전제**: Day 3 완료 (Borrowing 이해)

> **주의**: 라이프타임은 Rust에서 가장 개념적으로 어려운 부분이다. 처음에 헷갈리는 것은 정상이다. 핵심 WHY를 집중해서 이해하자.

---

## 학습 목표

- 라이프타임 어노테이션이 **왜** 필요한지 설명할 수 있다
- `'a` 어노테이션을 함수 시그니처에 올바르게 적을 수 있다
- 구조체에 참조를 담을 때 라이프타임이 필요한 이유를 설명할 수 있다
- 라이프타임 생략(elision) 규칙 3가지를 알고 있다

---

## 1. 라이프타임이란?

**라이프타임**: 참조가 유효한 스코프의 범위.

모든 참조에는 라이프타임이 있다. 대부분의 경우 컴파일러가 추론한다.  
컴파일러가 추론할 수 없을 때 프로그래머가 명시해야 한다.

```rust
// 라이프타임이 명확한 경우 — 컴파일러가 자동 추론
let x = 5;
let r = &x;  // r의 라이프타임 = x가 살아있는 동안
println!("{}", r);
```

---

## 2. 문제: 어떤 참조를 반환할지 모를 때

```rust
// 이 함수는 컴파일 에러!
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

컴파일러 입장: "반환되는 `&str`이 `x`의 수명인가, `y`의 수명인가?"  
런타임에 결정되므로 컴파일러는 알 수 없다 → 에러.

---

## 3. 라이프타임 어노테이션

`'a`라는 이름으로 "이 참조들의 수명은 같다"고 컴파일러에 알려준다.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

**해석**: "입력 `x`와 `y` 중 수명이 더 짧은 것이 반환값의 수명이다."

어노테이션은 수명을 **변경하지 않는다** — 단지 컴파일러에게 관계를 **알려줄** 뿐이다.

```rust
fn main() {
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(s1.as_str(), s2.as_str());
        println!("{}", result); // OK — s1, s2 모두 살아있음
    }
    // println!("{}", result); // 에러! s2가 drop됨, result가 s2를 가리킬 수 있음
}
```

> **C++ 비교**: C++에서는 이 코드가 컴파일되지만 댕글링 포인터로 UB가 발생할 수 있다. Rust는 컴파일 타임에 잡는다.

---

## 4. 구조체에 참조 담기

구조체가 참조를 필드로 가지면 라이프타임 어노테이션이 필요하다.

```rust
struct Important<'a> {
    part: &'a str,  // 이 구조체는 part가 살아있는 동안만 유효
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        first_sentence = &novel[..i];
    }
    let imp = Important { part: first_sentence };
    println!("{}", imp.part);
}
```

**의미**: `Important<'a>`의 인스턴스는 `part`가 참조하는 값보다 오래 살 수 없다.

---

## 5. 라이프타임 생략(Elision) 규칙

매번 어노테이션을 쓰면 번거롭다. 컴파일러는 3가지 규칙으로 자동 추론한다.

**규칙 1**: 각 참조 입력 파라미터는 별도의 라이프타임을 가진다.
```rust
fn foo(x: &str, y: &str) → 내부적으로: fn foo<'a, 'b>(x: &'a str, y: &'b str)
```

**규칙 2**: 입력 라이프타임이 하나뿐이면, 그 라이프타임이 모든 출력에 적용된다.
```rust
fn first_word(s: &str) -> &str  →  fn first_word<'a>(s: &'a str) -> &'a str
```

**규칙 3**: 메서드에서 `&self` 또는 `&mut self`가 있으면, 그 라이프타임이 모든 출력에 적용된다.

이 3규칙으로 추론이 안 되면 명시해야 한다.

---

## 6. 정적 라이프타임 `'static`

프로그램 전체 기간 동안 살아있는 참조.

```rust
let s: &'static str = "hello"; // 문자열 리터럴은 바이너리에 저장됨
```

> 컴파일 에러를 `'static`으로 해결하려는 유혹을 조심하자. 대부분은 진짜 라이프타임 문제를 숨기는 것이다.

---

## 7. 제네릭 + 트레이트 바운드 + 라이프타임 종합

```rust
use std::fmt::Display;

fn longest_with_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("발표: {}", ann);
    if x.len() > y.len() { x } else { y }
}
```

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: longest 함수
두 문자열 슬라이스를 받아 더 긴 것을 반환하는 `longest<'a>(x: &'a str, y: &'a str) -> &'a str`를 작성하세요.

### 문제 2: 구조체 라이프타임
`content: &str` 필드를 가진 `Excerpt<'a>` 구조체를 정의하고, `display(&self)` 메서드를 구현하세요.  
main에서 인스턴스를 만들고 사용하세요.

### 문제 3 (도전): 라이프타임 에러 분석
주석의 코드가 왜 에러인지 분석하고 고치세요. 단, 소유권을 이전하는 방식(`clone()`)은 사용 금지 — 참조와 라이프타임으로만 해결하세요.

---

## 핵심 체크리스트

- [ ] 라이프타임 어노테이션이 수명을 변경하는 게 아니라 관계를 기술한다는 것을 이해했다
- [ ] `fn foo<'a>(x: &'a str, y: &'a str) -> &'a str`를 말로 설명할 수 있다
- [ ] 생략 규칙 3가지를 알고, 언제 명시가 필요한지 판단할 수 있다
- [ ] 구조체에 참조를 담을 때 왜 어노테이션이 필요한지 설명할 수 있다
