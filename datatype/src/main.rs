fn main() {
    // tuple
    let tuple: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tuple;
    println!("The value of y is {}.", y);

    let five_hundred = tuple.0;

    println!("The value of five_hundred is {}.", five_hundred);

    // array
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let a = [3;5];

    for (_index, value) in a.iter().enumerate() {
        println!("The value of _index is {}.", value);
    }
}
