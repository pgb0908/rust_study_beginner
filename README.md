# Rust 1주일 커리큘럼 — 초급 → 중급

**대상**: C/C++ 경험자, Rust 입문  
**목표**: Ownership/Borrowing/Lifetime/Trait/Generic의 WHY를 이해한 중급자  
**하루 학습 시간**: 2~3시간

---

## 주간 커리큘럼 개요

| Day | 주제 | 핵심 개념 | WHY |
|-----|------|-----------|-----|
| 1 | 기본 문법 | 변수, 타입, 함수, match | Rust의 기본 언어 구조 익히기 |
| 2 | Ownership + Move | 소유권 3규칙, Move, Clone, Copy | double free / use-after-free 원천 차단 |
| 3 | Borrowing + References | &T, &mut T, borrow checker | 데이터 레이스, 댕글링 참조 차단 |
| 4 | Lifetime | 'a 어노테이션, elision 규칙 | 댕글링 참조를 컴파일 타임에 차단 |
| 5 | Struct + Trait | impl, trait, dyn, derive | 상속 없는 다형성, 외부 타입 확장 |
| 6 | Generic + 에러처리 | T: Bound, Option, Result, ? | 타입 안전 재사용, null/예외 없는 에러 처리 |
| 7 | 미니 프로젝트 | CLI Todo 매니저 | 1~6일 개념 통합 실습 |

---

## 학습 방법

각 Day 폴더 구조:
```
dayN/
├── README.md        ← 여기서 시작 (개념 설명 + C++ 비교)
├── exercises/       ← TODO: 주석을 완성하세요
│   ├── Cargo.toml
│   └── src/main.rs
└── solutions/       ← 막힐 때만 확인하세요
    ├── Cargo.toml
    └── src/main.rs
```

### 권장 학습 순서

1. `dayN/README.md`를 읽는다 (30~45분)
2. `dayN/exercises/src/main.rs`를 열고 TODO를 완성한다 (60~90분)
3. 컴파일 에러를 만나면 에러 메시지를 읽고 고친다 — 에러가 선생님이다
4. `cargo check`로 빠르게 확인, `cargo run`으로 실행
5. 막히면 `dayN/solutions/`를 참고한다
6. 핵심 체크리스트를 확인한다

```bash
# 실습 실행 방법
cd dayN/exercises
cargo run

# 정답 확인
cd dayN/solutions
cargo run
```

---

## 핵심 원칙: 에러 메시지를 읽어라

Rust 컴파일러의 에러 메시지는 매우 친절하다. C++ 템플릿 에러와 달리:
- 정확히 어느 줄이 문제인지 알려준다
- 왜 문제인지 설명한다
- 종종 어떻게 고치는지도 제안한다

```
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:7:14
   |
6  |     let r1 = &s;
   |              -- immutable borrow occurs here
7  |     let r3 = &mut s;
   |              ^^^^^^ mutable borrow occurs here
```

이 에러를 보고 포기하지 말 것. "borrow checker가 나를 가르치고 있다"고 생각하라.

---

## 1주일 후 자가 점검

다음 질문에 보지 않고 답할 수 있으면 중급자다:

1. Ownership의 3가지 규칙은?
2. `String`을 함수에 넘기면 왜 원본을 쓸 수 없게 되는가?
3. `&T`와 `&mut T`를 동시에 가질 수 없는 이유는?
4. 라이프타임 어노테이션이 수명을 바꾸는가, 아니면 관계를 기술하는가?
5. `dyn Trait`과 `impl Trait`(또는 Trait bound)의 차이는?
6. `Option<T>`와 `Result<T,E>`는 각각 어떤 문제를 해결하는가?
7. `?` 연산자는 내부적으로 무엇을 하는가?

---

## 다음 단계 (중급 이후)

- **클로저 + 이터레이터**: `map`, `filter`, `fold` 체이닝
- **스마트 포인터**: `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`
- **비동기 프로그래밍**: `async`/`await`, Tokio 런타임
- **모듈 시스템**: `mod`, `pub`, `use`, 크레이트 구조
- **트레이트 고급**: associated types, `impl Trait` return, `where` 절

추천 자료:
- [The Rust Book](https://doc.rust-lang.org/book/) (공식 무료 도서)
- [Rustlings](https://github.com/rust-lang/rustlings) (인터랙티브 연습)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
