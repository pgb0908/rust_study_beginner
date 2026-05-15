fn main() {
    println!("=== 문제 1: 참조로 함수 ===");
    let s = String::from("hello, world");
    let len = string_length(&s);
    println!("'{}' 의 길이: {}", s, len); // s는 여전히 사용 가능해야 함

    println!("\n=== 문제 2: 가변 참조로 수정 ===");
    let mut v = vec![1, 2, 3, 4, 5];
    increment_all(&mut v);
    println!("{:?}", v); // [2, 3, 4, 5, 6] 이어야 함

    println!("\n=== 문제 3: 첫 단어 찾기 ===");
    let sentence = String::from("hello world");
    let word = first_word(&sentence);
    println!("첫 단어: {}", word); // "hello"

    let no_space = "rustlang";
    let word2 = first_word(no_space);
    println!("첫 단어: {}", word2); // "rustlang"

    println!("\n=== 문제 4: Borrow checker 에러 수정 ===");
    borrow_fix();
}

fn string_length(s: &String) -> usize {
    // TODO: s의 소유권 없이 길이를 반환하세요
    // 힌트: s.len()
    todo!()
}

fn increment_all(v: &mut Vec<i32>) {
    // TODO: v의 모든 원소에 1을 더하세요
    // 힌트: for item in v.iter_mut() { *item += 1; }
    todo!()
}

fn first_word(s: &str) -> &str {
    // TODO: 첫 번째 공백 전까지의 슬라이스를 반환하세요
    // 공백이 없으면 전체 문자열 반환
    // 힌트: s.as_bytes(), .iter().enumerate(), b' '
    todo!()
}

fn borrow_fix() {
    let mut s = String::from("hello");

    // TODO: 아래 코드는 컴파일 에러입니다. 왜 에러인지 주석으로 설명하고
    // 에러 없이 같은 결과(r1, r2, r3 모두 출력)를 내도록 수정하세요.

    let r1 = &s;
    let r2 = &s;
    // let r3 = &mut s; // 에러 발생!
    println!("{} {}", r1, r2);

    // 힌트: r1, r2의 마지막 사용이 끝난 후에 &mut s를 만들면 됩니다
    let r3 = &mut s;
    r3.push_str(", world");
    println!("{}", r3);
}
