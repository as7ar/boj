fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("invalid input");
    let time: Vec<i32> = input.split_whitespace().map(|str| str.parse::<i32>().unwrap()).collect();

    let mut temp = time[0] * 60 + time[1] - 45;
    if temp < 0  { temp += 1440 }

    let hour = temp / 60;
    let min = temp % 60;

    println!("{} {}", hour, min)
}
// 24 * 60 = 1440분(하루)
// 상근아 일찍 일어나라
