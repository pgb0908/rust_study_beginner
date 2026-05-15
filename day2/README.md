# Day 2 — 소유권 (Ownership) + 이동 (Move)

**학습 시간**: 2~3시간  
**전제**: Day 1 완료

---

## 학습 목표

- Ownership의 3가지 규칙을 암기가 아닌 이해로 설명할 수 있다
- Move가 일어나는 순간을 코드에서 정확히 짚을 수 있다
- `Clone`과 `Copy`의 차이를 설명할 수 있다
- C++의 RAII와 Rust Ownership의 공통점/차이점을 설명할 수 있다

---

## 왜 Ownership이 존재하는가?

C/C++에서 발생하는 메모리 버그의 근원:
1. **Double free**: 같은 메모리를 두 번 해제
2. **Use after free**: 해제된 메모리에 접근
3. **Memory leak**: 해제를 잊음

C++은 이를 `RAII`(Resource Acquisition Is Initialization), `unique_ptr`, `shared_ptr`로 완화한다.  
Rust는 이를 **컴파일러 규칙**으로 원천 차단한다. 그 규칙이 바로 Ownership이다.

---

## 1. Ownership의 3가지 규칙

1. **각 값은 정확히 하나의 소유자(owner)를 가진다**
2. **소유자는 한 번에 하나만 존재할 수 있다**
3. **소유자가 스코프를 벗어나면 값은 자동으로 해제된다 (drop)**

```rust
fn main() {
    let s = String::from("hello");  // s가 "hello"의 소유자
}   // s가 스코프를 벗어남 → drop() 자동 호출 → 메모리 해제
```

> **C++ 비교**: `std::unique_ptr`가 소멸자에서 `delete`를 호출하는 것과 동일한 개념. 차이는 Rust에서는 모든 값이 기본적으로 이 규칙을 따른다.

---

## 2. Move (이동)

힙 데이터를 가진 타입은 대입 시 **Move**가 발생한다. Move 후 원래 변수는 사용 불가.

```rust
let s1 = String::from("hello");
let s2 = s1;            // s1의 소유권이 s2로 이동

// println!("{}", s1); // 컴파일 에러! s1은 더 이상 유효하지 않음
println!("{}", s2);     // OK
```

**왜 이렇게 동작하는가?**

`String`은 힙에 데이터를 저장한다. 단순 복사를 허용하면:
- `s1`과 `s2`가 같은 힙 메모리를 가리킨다
- 스코프를 벗어날 때 둘 다 `drop()`을 호출 → **double free**

Rust는 소유권을 이전하고 원래 변수를 무효화함으로써 이 문제를 원천 차단한다.

```
s1: [ptr → "hello", len: 5, cap: 5]   →   (무효화)
s2: [ptr → "hello", len: 5, cap: 5]   →   스코프 종료 시 drop
```

> **C++ 비교**: `std::unique_ptr`에서 `ptr2 = std::move(ptr1)` 후 `ptr1`이 `nullptr`가 되는 것과 유사. 차이는 Rust에서 컴파일러가 강제하고, C++에서는 프로그래머의 규율에 맡긴다.

---

## 3. Clone — 명시적 깊은 복사

Move 대신 진짜 복사가 필요하면 `clone()`을 명시적으로 호출한다.

```rust
let s1 = String::from("hello");
let s2 = s1.clone();    // 힙 데이터까지 복사 (비용이 있다!)

println!("{}", s1);     // OK — s1은 여전히 유효
println!("{}", s2);     // OK
```

`clone()`이 명시적인 이유: 비용이 있는 연산을 코드에서 눈에 보이게 만들기 위해.

---

## 4. Copy — 스택 타입의 암묵적 복사

스택에만 존재하는 단순한 타입은 `Copy` 트레이트를 구현한다.  
`Copy` 타입은 Move 대신 **복사**된다.

```rust
let x = 5;
let y = x;  // Copy 발생 (스택에 저장된 i32는 그냥 복사)

println!("{}", x);  // OK — x는 여전히 유효
println!("{}", y);  // OK
```

**Copy 트레이트를 구현하는 타입**: `i32`, `f64`, `bool`, `char`, `(T, U)` (T, U가 모두 Copy일 때), `[T; N]` (T가 Copy일 때)

**Copy를 구현하지 않는 타입**: `String`, `Vec<T>`, `Box<T>` — 힙을 사용하기 때문.

---

## 5. 함수와 Ownership

함수에 값을 넘기면 Move(또는 Copy)가 발생한다.

```rust
fn takes_ownership(s: String) {  // s가 소유권을 가져감
    println!("{}", s);
}   // s가 drop됨

fn makes_copy(x: i32) {          // i32는 Copy이므로 복사됨
    println!("{}", x);
}

fn main() {
    let s = String::from("hello");
    takes_ownership(s);          // s의 소유권이 함수로 이동
    // println!("{}", s);        // 컴파일 에러!

    let x = 5;
    makes_copy(x);               // x는 Copy이므로 여전히 유효
    println!("{}", x);           // OK
}
```

함수에서 소유권을 반환하는 것도 가능하다:

```rust
fn gives_ownership() -> String {
    let s = String::from("hello");
    s   // 소유권을 호출자에게 반환
}

fn main() {
    let s = gives_ownership();  // 소유권을 받음
    println!("{}", s);          // OK
}
```

> 소유권을 넘겼다가 돌려받는 패턴은 번거롭다. 이것이 Day 3에서 배울 **Borrowing**이 필요한 이유다.

---

## 숙제

`exercises/src/main.rs`를 열고 TODO를 완성하세요.

### 문제 1: Move 추적
주석의 각 줄에서 소유권이 어떻게 되는지 직접 실행해서 확인하세요.  
컴파일 에러가 나는 줄을 찾고 왜 에러가 나는지 주석으로 설명하세요.

### 문제 2: 소유권 반환
`String`을 받아서 대문자로 변환한 후 소유권을 다시 반환하는 함수 `to_uppercase_owned(s: String) -> String`을 작성하세요.  
(힌트: `s.to_uppercase()` 메서드 사용)

### 문제 3: Copy vs Clone 실험
`i32`, `f64`, `bool`, `String`, `Vec<i32>` 각각에 대해 대입 후 원본을 사용해보고,  
어떤 것이 Copy이고 어떤 것이 Move인지 주석으로 설명하세요.

---

## 핵심 체크리스트

- [ ] Ownership 3규칙을 보지 않고 말할 수 있다
- [ ] String 대입 시 왜 컴파일 에러가 나는지 double free로 설명할 수 있다
- [ ] `clone()`을 써야 하는 상황과 쓰면 안 되는 상황을 구분할 수 있다
- [ ] Copy 타입과 Move 타입의 차이를 타입 특성(스택 vs 힙)으로 설명할 수 있다
