use regex::regex;

fn parse_input(_input: &str) -> (Vec<char>, usize, usize) {
    let mut lines = _input.lines();
    let seedline = lines.next().unwrap();
    let startline = lines.next().unwrap();
    let lengthline = lines.next().unwrap();

    let seed: Vec<char> = String::from(&regex!(r"Seed: (\w+?)$").captures(seedline).unwrap()[1]).chars().collect();
    let start:usize = regex!(r"Password start: (\d+?)$").captures(startline).unwrap()[1].parse().unwrap();
    let length:usize = regex!(r"Password length: (\d+?)$").captures(lengthline).unwrap()[1].parse().unwrap();

    (seed, start, length)
}

fn step(seed: &Vec<char>, step: usize) -> Vec<char> {
    let append: Vec<char> = Vec::from(&seed[step-1..step+step-1]);
    let mut res = seed.clone();
    for c in append.iter().rev() {
        res.push(*c);
    }
    res
}

fn find_pw(seed: Vec<char>, start: usize, length: usize) -> String {
    let mut prev = seed.clone();
    let mut next = step(&prev, 1);
    let mut counter = 2;
    while next.len() < start+length {
        // println!("{prev:?}, {start}, {length}, {counter}");
        // println!("{next:?}");
        prev = next;
        next = step(&prev, counter);
        counter += 1;
    }
    let res:String = next[start-1..start+length-1].iter().collect();
    res
}
fn part1(_input: &str) -> String {
    let (seed, start, length) = parse_input(_input);
    println!("Seed: {seed:?}, start: {start}, length: {length}");
    find_pw(seed, start, length)
}

fn part2(_input: &str) -> String {
    let (seed, start, length) = parse_input(_input);
    let add: usize = 100000000000000;
    println!("Seed: {seed:?}, start: {}, length: {length}",start+add);
    find_pw(seed, start+add, length)
}

fn main() {
    let input = std::fs::read_to_string("inputs/day08.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = 
"Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), String::from("dceacbed"));
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), String::from("edebcaac"));
    }
}
