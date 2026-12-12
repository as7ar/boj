use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("invalid input");

    let a = input.trim().parse::<i32>().unwrap();

    input = String::new();
    io::stdin().read_line(&mut input).expect("invalid input");
    let c = input.clone().trim().parse::<i32>().unwrap();
    let mut b: Vec<i32> = input.clone()
        .trim().chars()
        .map(|c| c.to_digit(10).unwrap() as i32)
        .collect();
    b.reverse();

    for i in &b {
        println!("{}", *i * a);
    }

    println!("{}", a*c)
}