use std::fs;
/*

H står för Hell och kostar 12 kr.
G står för Guinness och kostar 37 kr.
M står för Monster och kostar 20 kr.

M och G 5kr rabatt


 */
const INPUT_FILE: &str = "input.txt";



fn total_sum(contents: &str) -> usize {

    let mut total = 0;

    for line in contents.lines() {

        let mut line_sum = 0;
        let mut count_m = 0;
        let mut count_g = 0;



        for ch in line.chars() {
            match ch {
                'H' => line_sum += 12,
                'G' => {
                    line_sum += 37;
                    count_g += 1;
                }
                'M' => {
                    line_sum += 20;
                    count_m += 1;
                }
                _ => {},
            }
        }
        let pairs = std::cmp::min(count_m, count_g);
        line_sum -= pairs * 5;

        total += line_sum;
    }

    total
}


fn main() {
    let contents = fs::read_to_string(INPUT_FILE)
        .expect("Something went wrong reading the file");

    let total = total_sum(&contents);

    println!("Total: {}", total);
}
