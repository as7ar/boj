use std::collections::HashMap;

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let dices: Vec<i32> = input.split_whitespace().map(|d| d.parse::<i32>().unwrap()).collect();
    let mut counts = HashMap::new();
    for dice in &dices {
        *counts.entry(*dice).or_insert(0) += 1;
    }

    let mut reward = 0;
    let mut biggest = 0;
    for dice in &dices {
        if *counts.get(dice).unwrap() ==3 {
            reward = 10000+dice*1000;
            break
        }
        if *counts.get(dice).unwrap() == 2 {
            reward = 1000+dice*100;
            break
        }
        if biggest<*dice {
            biggest=*dice;
            reward = biggest*100;
        }
    }
    println!("{reward}")
}