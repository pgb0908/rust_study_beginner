fn main() {
    println!("=== 문제 1: Move 추적 ===");
    ownership_trace();

    println!("\n=== 문제 2: 소유권 반환 ===");
    let s = String::from("hello rust");
    let upper = to_uppercase_owned(s);
    println!("{}", upper);
    // TODO: 아래 줄의 주석을 해제하면 어떻게 되나요? 왜 그런가요?
    // println!("{}", s);

    println!("\n=== 문제 3: Copy vs Clone ===");
    copy_vs_clone();
}

fn ownership_trace() {
    let s1 = String::from("hello");
    let s2 = s1; // TODO: 이 시점에 s1은 어떤 상태인가요?

    // TODO: 아래 줄들 중 컴파일 에러가 나는 줄을 찾고 왜인지 주석으로 설명하세요
    // println!("{}", s1);
    println!("{}", s2);

    let x = 42i32;
    let y = x; // TODO: x는 어떤 상태인가요? String과 다른 이유는?
    println!("{} {}", x, y); // 둘 다 사용 가능한지 확인
}

fn to_uppercase_owned(s: String) -> String {
    // TODO: s를 대문자로 변환해서 반환하세요
    // 힌트: s.to_uppercase() 사용
    todo!()
}

fn copy_vs_clone() {
    // TODO: 각 타입에 대해 대입 후 원본을 사용해보고
    // 주석으로 Copy인지 Move인지 설명하세요

    let a: i32 = 10;
    let b = a;
    // TODO: a를 출력해보세요. 성공하면 Copy, 실패하면 Move
    println!("a = {}", a);

    let c: f64 = 3.14;
    let d = c;
    // TODO: c를 출력해보세요
    println!("c = {}", c);

    let e: String = String::from("test");
    let f = e.clone(); // clone()으로 명시적 복사
    // TODO: e와 f를 모두 출력해보세요
    println!("e = {}, f = {}", e, f);

    let g: Vec<i32> = vec![1, 2, 3];
    let h = g; // TODO: Move가 일어납니다
    // TODO: g를 출력하면 어떻게 되나요? 주석으로 설명하세요
    // println!("{:?}", g); // 이 줄을 해제하면?
    println!("{:?}", h);
}
