fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("invalid input");
    let score = input.clone().trim().parse::<i32>().unwrap();
    match score {
        90..=100 => { println!("A") }
        80..=89 => { println!("B") }
        70..=79 => { println!("C") }
        60..=69 => { println!("D") }
        _ => { println!("F"); }
    }

}
// 시험 점수를 입력받아 90 ~ 100점은 A, 80 ~ 89점은 B, 70 ~ 79점은 C, 60 ~ 69점은 D, 나머지 점수는 F를 출력하는 프로그램을 작성하시오.
