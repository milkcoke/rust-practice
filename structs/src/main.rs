fn main() {
    let user1 = User {
        active: true,
        // why String::from instead of literal "username?"
        // String is not `&'static str`
        name: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 23
    };

    let user2 = User {
        active: false,
        ..user1
    };


    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);


    let scale = 2;

    let rect1 = Rectangle {
        width: 30,
        height: 50
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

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

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
