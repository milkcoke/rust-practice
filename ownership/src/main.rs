fn main() {
    // 1. s 가 스코프 내에 나타나면 유효하다
    // 2. 유효기간은 스코프 밖으로 벗어나기 전까지다.
    let str = "hello"; // literal, fixed size


    let mut s = String::from("hello");
    let a = &mut s;
    let b = a;

    a.push('!');
    b.push('?');


}

// & means reference
fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
