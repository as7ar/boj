fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let n: i32 = input.clone().trim().parse().unwrap();
    let mut result = 0;
    for i in 1..=n {
        result+=i
    }
    println!("{result}")
}