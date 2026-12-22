fn main() {
    // 1. s 가 스코프 내에 나타나면 유효하다
    // 2. 유효기간은 스코프 밖으로 벗어나기 전까지다.
    let str = "hello"; // literal, fixed size

    // let mut s = String::from("hello"); // Heap, 필요한 만큼 Heap 메모리 할당 요청

    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);

    println!("The length of '{}' is {}.", s2, len);

}


fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
