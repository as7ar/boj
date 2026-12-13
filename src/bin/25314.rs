fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let n = input.clone().trim().parse::<i32>().unwrap()/4;
    let mut result = String::new();
    for _ in 0..n { result.push_str("long ") }
    println!("{}int", result)
}