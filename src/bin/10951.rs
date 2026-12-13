fn main() { loop {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let numbers: Vec<i32> = input.trim()
        .split_whitespace().map(|str| str.parse::<i32>().unwrap()).collect();
    if numbers.is_empty() { break }
    let [a, b] = numbers[..2] else { break };
    println!("{}", a + b)
} }
