use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("invalid input");

    let numbers: Vec<i32> = input.split_whitespace().map(|str| str.parse().unwrap()).collect();

    let a = &numbers[0];
    let b = &numbers[1];

    println!("{}", *a + *b);
    println!("{}", *a - *b);
    println!("{}", *a * *b);
    println!("{}", *a / *b);
    println!("{}", *a % *b);
}
