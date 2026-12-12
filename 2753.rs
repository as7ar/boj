fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("invalid input");
    let year = input.clone().trim().parse::<i32>().unwrap();
    if year%4==0 && (year%100!=0 || year%400==0) {
        println!("1")
    } else {
        println!("0")
    }
}