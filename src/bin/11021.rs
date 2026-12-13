use std::io::{self, BufRead, BufWriter, Write};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let n: usize = lines.next().unwrap().unwrap().trim().parse().unwrap();

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    for i in 1..=n {
        let line = lines.next().unwrap().unwrap();
        let mut nums = line.split_whitespace().map(|s| s.parse::<i32>().unwrap());

        let a = nums.next().unwrap();
        let b = nums.next().unwrap();

        writeln!(out, "Case #{i}: {}", a + b).unwrap();
    }
}
