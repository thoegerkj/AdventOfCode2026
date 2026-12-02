fn index_of (c: char) -> u64 {
    let alphabet = ['r', 'o', 'y', 'g', 'b', 'v'];
    alphabet.iter().position(|&r| r == c).unwrap() as u64
}

fn part1(_input: &str) -> u64 {
    let mut res = 0;
    let mut pos = 0;
    for c in _input.chars() {
        res += (index_of(c)+ 5 - pos) % 6 + 1;
        pos = index_of(c);
    }
    res
}

fn count_of (s: &str, c: char) -> usize {
    s.chars()
     .filter(|&r| r == c)
     .count()
}

fn part2(_input: &str) -> u64 {
    let rearranged_string =
        "r".repeat(count_of(_input, 'r')) + 
        &"v".repeat(count_of(_input, 'v')) +
        &"b".repeat(count_of(_input, 'b')) +
        &"g".repeat(count_of(_input, 'g')) +
        &"y".repeat(count_of(_input, 'y')) +
        &"o".repeat(count_of(_input, 'o'));
    part1(rearranged_string.as_str())
}

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    let input = input.trim();
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";
    const EXAMPLE5: &str = "rybryb";
    const EXAMPLE6: &str = "vrvbvg";
    const EXAMPLE7: &str = "groovyyoyo";
    const EXAMPLE8: &str = "roygbvroygbvroygbv";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE1), 16);
    }
    #[test]
    fn example2() {
        assert_eq!(part1(EXAMPLE2), 11);
    }
    #[test]
    fn example3() {
        assert_eq!(part1(EXAMPLE3), 30);
    }
    #[test]
    fn example4() {
        assert_eq!(part1(EXAMPLE4), 35);
    }

    #[test]
    fn example5() {
        assert_eq!(part2(EXAMPLE5), 32);
    }
    #[test]
    fn example6() {
        assert_eq!(part2(EXAMPLE6), 33);
    }
    #[test]
    fn example7() {
        assert_eq!(part2(EXAMPLE7), 55);
    }
    #[test]
    fn example8() {
        assert_eq!(part2(EXAMPLE8), 103);
    }
}
