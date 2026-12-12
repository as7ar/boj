fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let x = input.trim().parse::<i32>().unwrap();
    input.clear();
    std::io::stdin().read_line(&mut input).unwrap();
    let y = input.trim().parse::<i32>().unwrap();

    println!("{}", match (x > 0, y > 0) {
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
        (true, false) => 4,
    });
}