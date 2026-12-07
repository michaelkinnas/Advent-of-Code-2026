use advent_of_code_2026::read_text_file;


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
    dbg!(last_pattern_position);
    last_pattern_position.to_string()
}


#[cfg(test)]
mod tests {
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


    // #[rstest]
    // #[case("obbvb", "16")]
    // #[case("roygbv", "11")]
    // #[case("vbgyor", "30")]
    // #[case("vvvvvv", "35")]
    // fn examples_part2(#[case] input: &Vec<char>, #[case] expected: &str) {
    //     assert_eq!(part1(input), expected)
    // }
}



fn main() {
    let robot_program = read_text_file("files/day_2_data.txt");

    let part1_result = part1(&robot_program);
    println!("Part 1: Distance is {:?}", part1_result);

}
