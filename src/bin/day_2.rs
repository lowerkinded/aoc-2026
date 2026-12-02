// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
// ^ + 3
//    ^ + 4
//        ^ + 2
//          ^ + 2
//            ^ + 5
//                 ^

// distance('r', 'g') = 3
// distance('g', 'o') = 4
// distance('o', 'g') = 2
// distance('g', 'v') = 2
// distance('v', 'b') = 5
//
// distance(0, 3) = 3
// distance(3, 1) = 4
// distance(1, 3) = 2
// distance(3, 5) = 2
// distance(5, 4) = 5
//
// distance(a, a) = 6
// distance(a, b) = (6 - a + b) % 6

fn color_to_index(color: char) -> u8 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexcepted color {color}"),
    }
}

fn distance(a: u8, b: u8) -> u8 {
    if a == b { 6 } else { (6 - a + b) % 6 }
}

fn main() -> std::io::Result<()> {
    let program = std::fs::read_to_string("day_2/input.txt")?;

    let mut current_color = color_to_index('r');
    let mut position = 0usize;

    let mut counts = [0; 6];

    for character in program.chars() {
        if character == '\n' {
            continue;
        }

        let next_color = color_to_index(character);

        counts[next_color as usize] += 1;

        position += distance(current_color, next_color) as usize;

        dbg!(current_color, next_color, position);

        current_color = next_color;
    }

    let mut current_color = color_to_index('r');
    let mut position = 0usize;

    for color in [0, 5, 4, 3, 2, 1] {
        if counts[color as usize] == 0 {
            continue;
        }

        position += distance(current_color, color) as usize;
        current_color = color;

        position += (counts[color as usize] - 1) * 6;

        dbg!(color, position);
    }

    Ok(())
}
