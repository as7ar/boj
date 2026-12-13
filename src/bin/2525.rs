fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("invalid input");
    let start_time: Vec<i32> = input.clone().split_whitespace().map(|str| str.parse::<i32>().unwrap()).collect();
    input.clear();
    std::io::stdin().read_line(&mut input).expect("invalid input");
    let cooking_time = input.clone().trim().parse::<i32>().unwrap();

    let mut temp = start_time[0] * 60 + start_time[1] + cooking_time;
    if temp >= 1440 { temp -= 1440 }

    println!("{} {}", temp/60, temp%60)
}