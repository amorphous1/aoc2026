use std::collections::HashMap;
pub fn part1(input: &str) -> u32 {
    top_three_ids(input, true)
}

pub fn part2(input: &str) -> u32 {
    top_three_ids(input, false)
}

fn top_three_ids(input: &str, most_common: bool) -> u32 {
    let mut id_to_count: HashMap<u32, u32> = HashMap::new();
    input.split('\n').for_each(|line| {
        let id: u32 = line.parse().unwrap();
        id_to_count.insert(id, id_to_count.get(&id).unwrap_or(&0) + 1);
    });
    let mut ids_and_counts: Vec<_> = id_to_count.iter().collect();
    ids_and_counts.sort_by(|(_id1, count1), (_id2, count2)|
        if most_common { count2.cmp(count1) } else { count1.cmp(count2) }
    );
    ids_and_counts[0].0 * ids_and_counts[1].0 * ids_and_counts[2].0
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
        assert_eq!(part2(sample_input), 193050);
    }
}