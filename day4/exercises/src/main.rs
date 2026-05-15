fn main() {
    println!("=== 문제 1: longest ===");
    let s1 = String::from("long string is long");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(s1.as_str(), s2.as_str());
        println!("더 긴 문자열: {}", result);
    }

    println!("\n=== 문제 2: 구조체 라이프타임 ===");
    let text = String::from("Rust는 안전하고 빠른 언어입니다. 배워봅시다.");
    let excerpt = Excerpt {
        content: &text[..text.find('.').unwrap_or(text.len())],
    };
    excerpt.display();

    println!("\n=== 문제 3: 라이프타임 에러 분석 ===");
    lifetime_error_fix();
}

// TODO: 라이프타임 어노테이션을 추가해서 컴파일되게 하세요
fn longest(x: &str, y: &str) -> &str {
    todo!()
}

// TODO: 라이프타임 어노테이션이 있는 구조체를 정의하세요
struct Excerpt<'a> {
    // TODO: content 필드 추가
    content: &'a str,
}

// TODO: Excerpt에 display 메서드 구현 (self의 content를 출력)
impl<'a> Excerpt<'a> {
    fn display(&self) {
        todo!()
    }
}

fn lifetime_error_fix() {
    // TODO: 아래 코드의 문제점을 분석하고 수정하세요
    // clone() 사용 금지 — 참조와 라이프타임으로만 해결
    let s1 = String::from("hello");
    let result;
    {
        let s2 = String::from("world longer");
        // TODO: 이 블록 안에서 result를 출력하도록 코드를 수정하세요
        // (블록 밖에서 result를 쓰려면 s2보다 오래 살 수 없습니다)
        result = longest(s1.as_str(), s2.as_str());
        println!("결과: {}", result); // 여기서 출력
    }
    // result를 여기서 쓰려면 어떻게 해야 할까요?
    // 힌트: s2가 블록 밖으로 나와야 합니다
}
