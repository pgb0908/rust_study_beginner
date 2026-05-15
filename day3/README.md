# Day 3 — 빌림 (Borrowing) + 참조 (References)

**학습 시간**: 2~3시간  
**전제**: Day 2 완료 (Ownership 이해)

---

## 학습 목표

- 소유권을 넘기지 않고 값을 참조하는 방법을 안다
- Borrow checker의 2가지 핵심 규칙을 설명할 수 있다
- `&T`와 `&mut T`의 차이와 제약을 설명할 수 있다
- 댕글링 참조(dangling reference)가 왜 Rust에서 불가능한지 설명할 수 있다

---

## 왜 Borrowing이 필요한가?

Day 2에서 함수에 `String`을 넘기면 소유권이 이전된다는 걸 배웠다.  
소유권을 다시 돌려받으려면 반환값으로 넘겨야 한다 — 번거롭다.

```rust
// 소유권 이전 방식 — 번거롭다
fn print_string(s: String) -> String {
    println!("{}", s);
    s  // 소유권 반환
}
```

해결책: **참조(Reference)** — 소유권 없이 값을 빌려 쓴다.

```rust
// 참조 방식 — 깔끔하다
fn print_string(s: &String) {  // 빌려서 사용, 소유권 이전 없음
    println!("{}", s);
}   // 참조만 drop됨, 원본은 영향 없음

fn main() {
    let s = String::from("hello");
    print_string(&s);  // &로 참조 전달
    println!("{}", s); // s는 여전히 유효
}
```

---

## 1. 공유 참조 `&T` (Shared Reference)

```rust
let s = String::from("hello");
let r = &s;          // s를 공유 참조로 빌림

println!("{}", r);   // OK — 읽기 가능
// *r = String::from("world"); // 에러! 공유 참조는 쓰기 불가
```

- `&T`로는 값을 **읽기만** 가능
- 동시에 여러 개의 `&T`가 존재할 수 있다

```rust
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
let r3 = &s;
println!("{} {} {}", r1, r2, r3); // 여러 공유 참조 동시 사용 OK
```

> **C++ 비교**: `const std::string&`과 동일. 여러 곳에서 동시에 읽어도 안전하다.

---

## 2. 가변 참조 `&mut T` (Mutable Reference)

```rust
let mut s = String::from("hello");
let r = &mut s;      // 가변 참조 — s 자체가 mut이어야 한다

r.push_str(", world");
println!("{}", r);   // "hello, world"
```

**핵심 규칙**: 가변 참조는 **단 하나만** 존재할 수 있다.

```rust
let mut s = String::from("hello");

let r1 = &mut s;
// let r2 = &mut s;  // 에러! 가변 참조가 동시에 두 개 불가

println!("{}", r1);
```

---

## 3. Borrow Checker의 2가지 규칙

1. **공유 참조(`&T`)는 여러 개 가능, 단 동시에 가변 참조(`&mut T`)는 불가**
2. **가변 참조(`&mut T`)는 동시에 하나만 가능**

요약: **여러 개의 `&T` OR 하나의 `&mut T` — 둘 다는 안 된다.**

```rust
let mut s = String::from("hello");

let r1 = &s;       // 공유 참조 — OK
let r2 = &s;       // 공유 참조 — OK
// let r3 = &mut s; // 에러! r1, r2가 살아있는 동안 &mut 불가

println!("{} {}", r1, r2); // r1, r2 마지막 사용
// 이후 r1, r2의 수명 종료

let r3 = &mut s;   // OK — r1, r2 수명이 끝난 후
println!("{}", r3);
```

**왜 이 규칙인가?**

- `&T` 여러 개: 모두 읽기만 하므로 서로 방해하지 않음 → 안전
- `&mut T` 동시에 두 개: 두 곳에서 동시에 수정 → **데이터 레이스** → 위험
- `&T`와 `&mut T` 동시에: 읽는 도중 값이 바뀔 수 있음 → **iterator invalidation** → 위험

> **C++ 비교**: C++에서 `const T&`와 `T&`를 동시에 허용하다가 생기는 버그(iterator invalidation 등)를 Rust는 컴파일 타임에 차단한다.

---

## 4. 댕글링 참조 (Dangling Reference) — 불가능

```rust
fn dangle() -> &String {   // 에러! 댕글링 참조 반환 불가
    let s = String::from("hello");
    &s
}   // s가 drop됨 → &s는 해제된 메모리를 가리킴 → 위험!
```

Rust 컴파일러는 이 코드를 **컴파일 단계에서 거부**한다.

올바른 방법: 소유권을 반환

```rust
fn no_dangle() -> String {
    let s = String::from("hello");
    s   // 소유권 반환 — drop 없이 caller로 이동
}
```

> **C++ 비교**: C++에서 지역 변수의 포인터/참조를 반환하면 UB(Undefined Behavior). 컴파일은 되지만 런타임에 크래시. Rust는 이를 컴파일 타임에 잡는다.

---

## 5. 슬라이스 (Slice) — 참조의 응용

슬라이스는 컬렉션의 일부를 참조하는 방법이다.

```rust
let s = String::from("hello world");
let hello = &s[0..5];   // "hello" — s의 일부를 참조
let world = &s[6..11];  // "world"

let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];   // [2, 3] — &[i32] 타입
```

문자열 슬라이스 `&str`은 `&String`보다 더 유연하다:

```rust
fn first_word(s: &str) -> &str {    // &str은 &String과 &str 모두 받을 수 있다
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' { return &s[0..i]; }
    }
    &s[..]
}
```

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: 참조로 함수 작성
`String`의 소유권을 가져가지 않고 길이를 반환하는 함수 `string_length(s: &String) -> usize`를 작성하세요.

### 문제 2: 가변 참조로 수정
`Vec<i32>`를 받아 모든 원소에 1을 더하는 함수 `increment_all(v: &mut Vec<i32>)`를 작성하세요.

### 문제 3: 첫 단어 찾기
문자열에서 첫 번째 단어를 반환하는 `first_word(s: &str) -> &str`를 작성하세요.  
공백이 없으면 전체 문자열을 반환하세요.

### 문제 4 (도전): Borrow checker 에러 수정
주석 처리된 코드가 왜 에러인지 설명하고, 에러 없이 같은 결과를 내도록 수정하세요.

---

## 핵심 체크리스트

- [ ] `&T`와 `&mut T` 중 어느 것을 써야 하는지 즉시 판단할 수 있다
- [ ] "여러 개의 &T OR 하나의 &mut T" 규칙을 데이터 레이스 개념으로 설명할 수 있다
- [ ] C++의 댕글링 포인터 문제가 Rust에서 왜 불가능한지 설명할 수 있다
- [ ] `&String`과 `&str`의 차이를 설명할 수 있다
