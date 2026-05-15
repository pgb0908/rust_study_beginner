fn main() {
    println!("=== 문제 1: 참조로 함수 ===");
    let s = String::from("hello, world");
    let len = string_length(&s);
    println!("'{}' 의 길이: {}", s, len);

    println!("\n=== 문제 2: 가변 참조로 수정 ===");
    let mut v = vec![1, 2, 3, 4, 5];
    increment_all(&mut v);
    println!("{:?}", v);

    println!("\n=== 문제 3: 첫 단어 찾기 ===");
    let sentence = String::from("hello world");
    let word = first_word(&sentence);
    println!("첫 단어: {}", word);

    let no_space = "rustlang";
    let word2 = first_word(no_space);
    println!("첫 단어: {}", word2);

    println!("\n=== 문제 4: Borrow checker 에러 수정 ===");
    borrow_fix();
}

fn string_length(s: &String) -> usize {
    s.len()
}

fn increment_all(v: &mut Vec<i32>) {
    for item in v.iter_mut() {
        *item += 1;
    }
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

fn borrow_fix() {
    let mut s = String::from("hello");

    // r1, r2 공유 참조를 먼저 사용하고 수명을 끝냄
    let r1 = &s;
    let r2 = &s;
    println!("{} {}", r1, r2);
    // 여기서 r1, r2 수명 종료 (Non-Lexical Lifetimes)

    // r1, r2 수명이 끝난 후에 &mut s 생성 — OK
    let r3 = &mut s;
    r3.push_str(", world");
    println!("{}", r3);
}
