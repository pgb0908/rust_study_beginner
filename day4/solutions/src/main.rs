fn main() {
    println!("=== 문제 1: longest ===");
    let s1 = String::from("long string is long");
    {
        let s2 = String::from("xyz");
        let result = longest(s1.as_str(), s2.as_str());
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

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

struct Excerpt<'a> {
    content: &'a str,
}

impl<'a> Excerpt<'a> {
    fn display(&self) {
        println!("발췌: {}", self.content);
    }
}

fn lifetime_error_fix() {
    let s1 = String::from("hello");
    // s2를 블록 밖으로 꺼내면 result도 블록 밖에서 쓸 수 있음
    let s2 = String::from("world longer");
    let result = longest(s1.as_str(), s2.as_str());
    println!("결과: {}", result);
    // result의 수명 = min(s1, s2)의 수명 — 둘 다 여기서 살아있으므로 OK
}
