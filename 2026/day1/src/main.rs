use std::error::Error;

fn day1() -> Result<(usize, usize), Box<dyn Error>> {
    let mut ids: Vec<usize> = std::fs::read_to_string("input.txt")?
        .trim()
        .split('\n')
        .into_iter()
        .map(|num| num.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    ids.sort_unstable();

    let mut cur_id = ids[0];
    let mut cur_count = 1;
    let mut frequency_list = Vec::new();

    for i in 1..=ids.len() {
        if i != ids.len() {
            if ids[i] == cur_id {
                cur_count += 1;
            } else {
                frequency_list.push((cur_id, cur_count));
                cur_id = ids[i];
                cur_count = 1;
            }
        } else {
            frequency_list.push((cur_id, cur_count));
        }
    }

    frequency_list.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    let len = frequency_list.len();

    let part1 = frequency_list[len - 1].0 * frequency_list[len - 2].0 * frequency_list[len - 3].0;
    let part2 = frequency_list[0].0 * frequency_list[1].0 * frequency_list[2].0;

    Ok((part1, part2))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (part1, part2) = day1()?;
    println!("Day 1.1 Answer is {}", part1);
    println!("Day 1.2 Answer is {}", part2);

    Ok(())
}
