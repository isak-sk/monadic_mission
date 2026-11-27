use std::collections::HashSet;
use std::fs;
use std::io;

type Pos = (usize, usize);

fn reaches(a: Pos, b: Pos) -> bool {
    a.0.abs_diff(b.0) <= 2 && a.1.abs_diff(b.1) <= 2
}

fn parse(input: &str) -> (HashSet<Pos>, Option<Pos>) {
    let mut tnts = HashSet::new();
    let mut gustav = None;
    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            match ch {
                'T' => { tnts.insert((x, y)); }
                'G' => {
                    tnts.insert((x, y));
                    gustav = Some((x, y));
                }
                _ => {}
            }
        }
    }
    (tnts, gustav)
}

fn count_explosions(mut tnts: HashSet<Pos>, start: Pos) -> usize {
    let total = tnts.len();
    tnts.remove(&start);
    let mut stack = vec![start];

    while let Some(current) = stack.pop() {
        tnts.retain(|&t| {
            let hit = reaches(current, t);
            if hit {
                stack.push(t);
            }
            !hit
        });
    }

    total - tnts.len()
}

fn main() -> io::Result<()> {
    let contents = fs::read_to_string("input_tnt.txt")?;
    let (tnts, gustav) = parse(&contents);
    let total = gustav.map_or(0, |g| count_explosions(tnts, g));
    println!("Total: {total}");
    Ok(())
}