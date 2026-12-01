use std::io::BufRead;
use std::str::FromStr;

fn main() -> std::io::Result<()> {
    let file = std::fs::File::open("day_1/input.txt")?;

    let mut occurences: Vec<_> = [None; 1000].into_iter().enumerate().collect();

    for line in std::io::BufReader::new(file).lines() {
        let line = line?;

        if let Ok(number) = u32::from_str(&line) {
            let (_, count) = &mut occurences[number as usize];

            if let Some(x) = count {
                *x += 1;
            } else {
                *count = Some(1);
            }
        }
    }

    occurences.sort_by(|(_, a), (_, b)| Ord::cmp(b, a));

    if let Some((first_none_index, _)) = occurences
        .iter()
        .enumerate()
        .find(|(_, (_, count))| count.is_none())
    {
        occurences.truncate(first_none_index);
    }

    let len = occurences.len();

    dbg!(occurences[0].0 * occurences[1].0 * occurences[2].0);

    dbg!(occurences[len - 1].0 * occurences[len - 2].0 * occurences[len - 3].0);

    Ok(())
}
