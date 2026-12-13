fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let num = input.clone().trim().parse::<i32>().unwrap();
    for i in 1..=9 {
        println!("{} * {} = {}", num, i, num * i)
    }
}
