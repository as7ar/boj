fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("");
    let num_of_mul = input.clone().trim().parse::<i32>().unwrap();
    let mut multi: Vec<Vec<i32>> = Vec::new();

    for _ in 0..num_of_mul {
        input.clear();
        std::io::stdin().read_line(&mut input).expect("");
        let nums: Vec<i32> = input.trim().split_whitespace().map(|str| str.parse::<i32>().unwrap()).collect();
        multi.push(nums)
    }

    for nums in multi {
        println!("{}", nums[0]+nums[1])
    }
}