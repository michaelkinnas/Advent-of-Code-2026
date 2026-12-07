use advent_of_code_2026::read_text_file;
use std::collections::HashMap;

fn part1(input: &str) -> String {
    let robot_program: Vec<char> = input.chars().collect();
    let pattern: Vec<char> = ['r', 'o', 'y', 'g', 'b', 'v'].to_vec();
    let mut last_pattern_position = 0;
    for char in robot_program {
        if !pattern.contains(&char) {
            eprint!("Robot program contains an invalid character {char}");
            std::process::exit(-1);
        }
        last_pattern_position += 1;
        while char != pattern[last_pattern_position % pattern.len()] {
            last_pattern_position += 1;
        }
    }
    last_pattern_position.to_string()
}

fn part2(input: &str) -> String {
    let robot_program: Vec<char> = input.chars().collect();
    let pattern: Vec<char> = ['r', 'v', 'b', 'g', 'y', 'o'].to_vec();
    
    let mut char_counts: HashMap<char, usize> = HashMap::new();
    for char in robot_program {
        *char_counts.entry(char).or_insert(0usize) += 1;
    }
    let mut new_program: Vec<char> = Vec::new();
    for char in pattern {
        if char_counts.contains_key(&char) {
            let count = *char_counts.get(&char).unwrap();                    
            for _ in 0..count {
                new_program.push(char);
            }
        }
    }
    let program = new_program.iter().cloned().collect::<String>();
    part1(&program)
}


#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn examples_part1(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part1(input), expected)
    }

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn examples_part2(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part2(input), expected)
    }
}


fn main() {
    let robot_program: String = read_text_file("files/day_2_data.txt");
    let part1_result: String = part1(&robot_program);
    println!("Part 1: Distance is {:?}", part1_result);
    let part2_result: String = part2(&robot_program);
    println!("Part 2: Distance is {:?}", part2_result);
}

