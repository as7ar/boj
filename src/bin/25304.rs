fn main() {
    let mut input = String::new(); input_value(&mut input);
    let total = input.clone().trim().parse::<i32>().unwrap();
    input_value(&mut input);
    let num_of_comp = input.clone().trim().parse::<i32>().unwrap();
    let mut result = 0;
    for _ in 0..num_of_comp {
        input_value(&mut input);
        let i: Vec<i32> = input.clone().trim()
            .split_whitespace().map(|str| str.parse::<i32>().unwrap())
            .collect();
        result+= i[0] * i[1]
    }
    println!("{}", if total==result { "Yes" } else { "No" })
}

fn input_value(input: &mut String) {
    input.clear();
    std::io::stdin().read_line(input).expect("");
}
