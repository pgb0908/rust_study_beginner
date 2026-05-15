use std::fmt;
use std::io::{self, Write};

fn main() {
    let mut list = TodoList::new();
    println!("=== CLI Todo 매니저 ===");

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
            _ => println!("잘못된 선택입니다. 1~5를 입력하세요."),
        }
    }
    println!("프로그램을 종료합니다.");
}

#[derive(Debug, Clone)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
}

impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.completed { "완료" } else { "미완" };
        write!(f, "[{}] {}: {}", status, self.id, self.title)
    }
}

struct TodoList {
    todos: Vec<Todo>,
    next_id: u32,
}

#[derive(Debug)]
enum TodoError {
    NotFound(u32),
    AlreadyCompleted(u32),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::NotFound(id) => write!(f, "ID {}를 찾을 수 없습니다", id),
            TodoError::AlreadyCompleted(id) => write!(f, "ID {}는 이미 완료되었습니다", id),
        }
    }
}

impl TodoList {
    fn new() -> Self {
        TodoList { todos: Vec::new(), next_id: 1 }
    }

    fn add(&mut self, title: String) -> u32 {
        let id = self.next_id;
        self.todos.push(Todo { id, title, completed: false });
        self.next_id += 1;
        id
    }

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

    fn delete(&mut self, id: u32) -> Result<Todo, TodoError> {
        let pos = self.todos.iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        Ok(self.todos.remove(pos))
    }

    fn list(&self) -> &[Todo] {
        &self.todos
    }
}

fn read_line() -> Result<String, io::Error> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn parse_id(s: &str) -> Result<u32, String> {
    s.parse::<u32>().map_err(|_| format!("'{}' 은 유효한 ID가 아닙니다", s))
}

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
    let todos = list.list();
    if todos.is_empty() {
        println!("할 일이 없습니다.");
        return;
    }
    for todo in todos {
        println!("{}", todo);
    }
}

fn handle_complete(list: &mut TodoList) {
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
