# Day 7 — 종합 미니 프로젝트: CLI Todo 매니저

**학습 시간**: 2~3시간  
**전제**: Day 1~6 완료

---

## 학습 목표

- 1~6일에 배운 개념(Ownership, Borrowing, Lifetime, Struct, Trait, Generic, Result)을 하나의 프로그램으로 통합한다
- 실제 프로그램에서 각 개념이 어떤 역할을 하는지 체감한다

---

## 프로젝트: CLI Todo 매니저

다음 기능을 가진 커맨드라인 Todo 앱을 만드세요:

```
$ cargo run
1. 할 일 추가
2. 할 일 목록 보기
3. 할 일 완료 처리
4. 할 일 삭제
5. 종료
선택: _
```

---

## 사용되는 개념 매핑

| 기능 | 사용 개념 |
|------|-----------|
| `Todo` 구조체 | Day 5 — struct, derive |
| `TodoList` 구조체 | Day 6 — generic 응용 |
| 추가/삭제/완료 메서드 | Day 5 — impl, &mut self |
| 사용자 입력 파싱 | Day 6 — Result, ? 연산자 |
| 목록 출력 | Day 5 — Display trait |
| 할 일 찾기 | Day 6 — Option 메서드 |
| 에러 처리 | Day 6 — 커스텀 에러 타입 |

---

## 단계별 구현 가이드

### Step 1: 데이터 모델 정의 (15분)

```rust
#[derive(Debug, Clone)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
}
```

- `Todo`에 `Display` trait을 구현해서 `[완료] 1: 장보기` 또는 `[미완] 1: 장보기` 형태로 출력
- `TodoList` 구조체: `todos: Vec<Todo>`, `next_id: u32` 필드

### Step 2: TodoList 메서드 구현 (30분)

```rust
impl TodoList {
    fn new() -> Self { ... }
    fn add(&mut self, title: String) -> u32  // 추가된 id 반환
    fn complete(&mut self, id: u32) -> Result<(), TodoError>
    fn delete(&mut self, id: u32) -> Result<Todo, TodoError>
    fn list(&self) -> &[Todo]
    fn find_by_id(&self, id: u32) -> Option<&Todo>
}
```

### Step 3: 커스텀 에러 타입 (15분)

```rust
#[derive(Debug)]
enum TodoError {
    NotFound(u32),
    AlreadyCompleted(u32),
}

impl std::fmt::Display for TodoError { ... }
```

### Step 4: 사용자 입력 처리 (30분)

```rust
fn read_line() -> Result<String, std::io::Error> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn parse_id(s: &str) -> Result<u32, String> {
    s.parse::<u32>().map_err(|_| format!("'{}' 은 유효한 ID가 아닙니다", s))
}
```

### Step 5: 메인 루프 (30분)

```rust
fn main() {
    let mut list = TodoList::new();
    loop {
        print_menu();
        let choice = match read_line() {
            Ok(s) => s,
            Err(e) => { println!("입력 오류: {}", e); continue; }
        };
        match choice.as_str() {
            "1" => handle_add(&mut list),
            "2" => handle_list(&list),
            "3" => handle_complete(&mut list),
            "4" => handle_delete(&mut list),
            "5" => break,
            _ => println!("잘못된 선택입니다"),
        }
    }
    println!("프로그램을 종료합니다.");
}
```

---

## 힌트 모음

<details>
<summary>힌트 1: Vec에서 id로 찾기</summary>

```rust
fn find_by_id(&self, id: u32) -> Option<&Todo> {
    self.todos.iter().find(|todo| todo.id == id)
}
```
</details>

<details>
<summary>힌트 2: Vec에서 id로 삭제</summary>

```rust
fn delete(&mut self, id: u32) -> Result<Todo, TodoError> {
    let pos = self.todos.iter().position(|t| t.id == id)
        .ok_or(TodoError::NotFound(id))?;
    Ok(self.todos.remove(pos))
}
```
</details>

<details>
<summary>힌트 3: 완료 처리 (가변 참조로 찾기)</summary>

```rust
fn complete(&mut self, id: u32) -> Result<(), TodoError> {
    let todo = self.todos.iter_mut()
        .find(|t| t.id == id)
        .ok_or(TodoError::NotFound(id))?;
    if todo.completed {
        return Err(TodoError::AlreadyCompleted(id));
    }
    todo.completed = true;
    Ok(())
}
```
</details>

<details>
<summary>힌트 4: Display 구현</summary>

```rust
impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.completed { "완료" } else { "미완" };
        write!(f, "[{}] {}: {}", status, self.id, self.title)
    }
}
```
</details>

<details>
<summary>힌트 5: 메뉴 출력</summary>

```rust
fn print_menu() {
    println!("\n=== Todo 매니저 ===");
    println!("1. 할 일 추가");
    println!("2. 할 일 목록 보기");
    println!("3. 할 일 완료 처리");
    println!("4. 할 일 삭제");
    println!("5. 종료");
    print!("선택: ");
    std::io::Write::flush(&mut std::io::stdout()).unwrap();
}
```
</details>

---

## 도전 과제 (시간이 남으면)

- [ ] Todo에 `priority: u8` 필드 추가, 목록을 우선순위로 정렬
- [ ] 완료된 항목만 보기 / 미완료 항목만 보기 필터 기능
- [ ] `serde_json` 크레이트를 사용해 파일에 저장/불러오기 (`Cargo.toml`에 의존성 추가)

---

## 1주일 학습 회고

이번 주에 배운 핵심 개념과 그 WHY:

| 개념 | WHY |
|------|-----|
| Ownership | double free, use-after-free를 컴파일 타임에 차단 |
| Borrowing | 소유권 이전 없이 값을 공유, 데이터 레이스 차단 |
| Lifetime | 댕글링 참조를 컴파일 타임에 차단 |
| Trait | 상속 없이 다형성, 외부 타입에도 구현 가능 |
| Generic | 코드 중복 없이 타입 안전 재사용 |
| Result/Option | null/예외 없는 명시적 에러 처리 |

**다음 단계 (중급 이후)**
- 클로저(Closure)와 이터레이터 체이닝
- 스마트 포인터 (`Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`)
- 비동기 프로그래밍 (`async`/`await`, Tokio)
- 모듈 시스템과 크레이트 구조
- 트레이트 고급 (`associated types`, `impl Trait`, `where` 절)
