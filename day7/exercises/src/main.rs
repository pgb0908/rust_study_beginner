use std::fmt;
use std::io::{self, Write};

fn main() {
    let mut list = TodoList::new();
    println!("=== CLI Todo 매니저 ===");
    println!("Day 1~6에서 배운 모든 개념을 활용합니다!\n");

    loop {
        print_menu();
        let choice = match read_line() {
            Ok(s) => s,
            Err(e) => {
                println!("입력 오류: {}", e);
                continue;
            }
        };

        match choice.as_str() {
            "1" => handle_add(&mut list),
            "2" => handle_list(&list),
            "3" => handle_complete(&mut list),
            "4" => handle_delete(&mut list),
            "5" => break,
            _ => println!("잘못된 선택입니다. 1~5를 입력하세요."),
        }
    }
    println!("프로그램을 종료합니다.");
}

// ===== 데이터 모델 =====

// TODO: Todo 구조체 정의
// 필드: id: u32, title: String, completed: bool
// derive: Debug, Clone
#[derive(Debug, Clone)]
struct Todo {
    // TODO
}

// TODO: Todo에 Display trait 구현
// 출력 형태: "[완료] 1: 장보기" 또는 "[미완] 1: 장보기"
impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// TODO: TodoList 구조체 정의
// 필드: todos: Vec<Todo>, next_id: u32
struct TodoList {
    // TODO
}

// ===== 에러 타입 =====

// TODO: TodoError enum 정의
// 변형: NotFound(u32), AlreadyCompleted(u32)
#[derive(Debug)]
enum TodoError {
    // TODO
}

// TODO: TodoError에 Display trait 구현
impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// ===== TodoList 메서드 =====

impl TodoList {
    fn new() -> Self {
        // TODO
        todo!()
    }

    // 할 일 추가 — 추가된 id 반환
    fn add(&mut self, title: String) -> u32 {
        // TODO
        todo!()
    }

    // id로 완료 처리
    fn complete(&mut self, id: u32) -> Result<(), TodoError> {
        // TODO: id에 해당하는 Todo를 찾아 completed = true
        // 없으면 TodoError::NotFound, 이미 완료면 TodoError::AlreadyCompleted
        todo!()
    }

    // id로 삭제 — 삭제된 Todo 반환
    fn delete(&mut self, id: u32) -> Result<Todo, TodoError> {
        // TODO: id에 해당하는 Todo를 찾아 Vec에서 제거 후 반환
        // 없으면 TodoError::NotFound
        todo!()
    }

    // 전체 목록 반환
    fn list(&self) -> &[Todo] {
        // TODO
        todo!()
    }
}

// ===== 입력 처리 =====

fn read_line() -> Result<String, io::Error> {
    // TODO: stdin에서 한 줄 읽어 앞뒤 공백 제거 후 반환
    todo!()
}

fn parse_id(s: &str) -> Result<u32, String> {
    // TODO: 문자열을 u32로 파싱, 실패 시 에러 메시지 반환
    todo!()
}

// ===== 메뉴 핸들러 =====

fn print_menu() {
    println!("\n--- 메뉴 ---");
    println!("1. 할 일 추가");
    println!("2. 할 일 목록 보기");
    println!("3. 할 일 완료 처리");
    println!("4. 할 일 삭제");
    println!("5. 종료");
    print!("선택: ");
    io::stdout().flush().unwrap();
}

fn handle_add(list: &mut TodoList) {
    // TODO: 할 일 제목 입력받아 추가
    print!("할 일 제목: ");
    io::stdout().flush().unwrap();
    match read_line() {
        Ok(title) if !title.is_empty() => {
            let id = list.add(title);
            println!("추가됨 (ID: {})", id);
        }
        Ok(_) => println!("제목을 입력해주세요"),
        Err(e) => println!("오류: {}", e),
    }
}

fn handle_list(list: &TodoList) {
    // TODO: 전체 목록 출력
    let todos = list.list();
    if todos.is_empty() {
        println!("할 일이 없습니다.");
        return;
    }
    for todo in todos {
        println!("{}", todo); // Display trait 사용
    }
}

fn handle_complete(list: &mut TodoList) {
    // TODO: ID 입력받아 완료 처리
    print!("완료할 ID: ");
    io::stdout().flush().unwrap();
    match read_line().and_then(|s| Ok(parse_id(&s))) {
        Ok(Ok(id)) => match list.complete(id) {
            Ok(()) => println!("완료 처리됨"),
            Err(e) => println!("오류: {}", e),
        },
        Ok(Err(e)) => println!("오류: {}", e),
        Err(e) => println!("입력 오류: {}", e),
    }
}

fn handle_delete(list: &mut TodoList) {
    // TODO: ID 입력받아 삭제
    print!("삭제할 ID: ");
    io::stdout().flush().unwrap();
    match read_line().and_then(|s| Ok(parse_id(&s))) {
        Ok(Ok(id)) => match list.delete(id) {
            Ok(todo) => println!("삭제됨: {}", todo),
            Err(e) => println!("오류: {}", e),
        },
        Ok(Err(e)) => println!("오류: {}", e),
        Err(e) => println!("입력 오류: {}", e),
    }
}
