fn main() {
    let user1 = User {
        active: true,
        // why String::from instead of literal "username?"
        // String is not `&'static str`
        name: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 23
    };
    println!("{}", user1.active);

    let user2 = User {
        active: false,
        ..user1
    };

    println!("{}", user1.active);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    println!("{}, {}, {}", black.0, black.1, black.2);
}

struct User {
    active: bool,
    name: String,
    email: String,
    sign_in_count: u64
}

struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
struct AlwaysEqual; // Unit struct
struct Rectangle {
    width: u32,
    height: u32
}
