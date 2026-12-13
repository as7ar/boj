fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let n = input.trim().parse::<i32>().unwrap();
    for _ in 0..n {
        
    }
}

fn fibonacci(n: i32) -> i32 {
    match n {
        0 => { 0 }
        1 => { 1 }
        _ => { fibonacci(n - 1) + fibonacci(n - 2) }
    }
}
