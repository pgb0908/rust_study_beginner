fn main() {
    println!("=== 문제 1: Move 추적 ===");
    ownership_trace();

    println!("\n=== 문제 2: 소유권 반환 ===");
    let s = String::from("hello rust");
    let upper = to_uppercase_owned(s);
    // s는 to_uppercase_owned로 이동했으므로 여기서 사용 불가
    println!("{}", upper);

    println!("\n=== 문제 3: Copy vs Clone ===");
    copy_vs_clone();
}

fn ownership_trace() {
    let s1 = String::from("hello");
    let s2 = s1;
    // s1은 Move되어 무효 상태 — 사용하면 컴파일 에러
    // String은 힙을 사용하므로 double free를 막기 위해 Move됨
    println!("{}", s2);

    let x = 42i32;
    let y = x;
    // x는 여전히 유효 — i32는 Copy 트레이트를 구현하므로 스택 복사
    println!("{} {}", x, y);
}

fn to_uppercase_owned(s: String) -> String {
    s.to_uppercase()
}

fn copy_vs_clone() {
    let a: i32 = 10;
    let b = a;
    println!("a = {}", a); // OK — i32는 Copy

    let c: f64 = 3.14;
    let d = c;
    println!("c = {}", c); // OK — f64는 Copy

    let e: String = String::from("test");
    let f = e.clone(); // clone()으로 힙 데이터 복사
    println!("e = {}, f = {}", e, f); // 둘 다 유효

    let g: Vec<i32> = vec![1, 2, 3];
    let h = g; // g → h로 Move
    // println!("{:?}", g); // 에러: g는 이미 Move됨
    println!("{:?}", h); // OK

    // 사용하지 않은 변수 경고 방지
    let _ = b;
    let _ = d;
}
