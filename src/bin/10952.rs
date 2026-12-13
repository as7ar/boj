fn main() { loop {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let numbers: Vec<i32> = input.trim()
        .split_whitespace().map(|str| str.parse::<i32>().unwrap()).collect();
    let [a, b] = numbers[..2] else {
        continue
    };
    if a==0 && b==0 { break }
    println!("{}", a + b)
} }
