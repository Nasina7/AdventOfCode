use std::error::Error;

fn day2() -> Result<(usize, usize), Box<dyn Error>> {
    let arr: Vec<usize> = std::fs::read_to_string("input.txt")?
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 5,
            'o' => 0,
            'y' => 1,
            'g' => 2,
            'b' => 3,
            'v' => 4,
            _ => unreachable!(),
        })
        .collect();

    let mut new_arr = arr.clone();
    new_arr.sort_unstable_by(|a, b| b.cmp(a));

    let mut offset = 5;
    let mut dist = 0;
    for cmd in arr {
        dist += if cmd != offset {
            ((cmd + 6) - offset) % 6
        } else {
            6
        };
        offset = cmd;
    }

    let mut offset = 5;
    let mut optimal_dist = 0;
    for cmd in new_arr {
        optimal_dist += if cmd != offset {
            ((cmd + 6) - offset) % 6
        } else {
            6
        };
        offset = cmd;
    }

    Ok((dist, optimal_dist))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (part1, part2) = day2()?;
    println!("Day 2.1 Answer is {}", part1);
    println!("Day 2.2 Answer is {}", part2);

    Ok(())
}
