pub fn part1(input: &str) -> u32 {
    let mut result: u32 = 0;
    input.split('\n').for_each(|line| {
        result += 1;
    });
    result
}

pub fn part2(input: &str) -> u32 {
    let mut result: u32 = 0;
    input.split('\n').for_each(|line| {
        result += 1;
    });
    result
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples() {
        let sample_input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!(part1(sample_input), 186276);
        // assert_eq!(part2(sample_input), 0);
    }
}