use std::collections::{HashMap, HashSet};


#[derive(Clone, Debug)]
enum Ins {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

fn convert_to_ins(ins: &str) -> Ins {
    match ins.trim() {
        "[oct]" => Ins::Oct,
        "[bksp]" => Ins::Bksp,
        s if s.starts_with("[*") => 
            Ins::Mult(s[2..s.len()-1].parse().unwrap()),
        s if s.starts_with("[/") => 
            Ins::Div(s[2..s.len()-1].parse().unwrap()),
        s if s.contains("->") => {
            let no_brackets = s.trim_matches('[').trim_matches(']');
            let from = no_brackets.trim_end_matches(char::is_numeric).trim_end_matches("->").parse().unwrap();
            let to = no_brackets.trim_start_matches(char::is_numeric).trim_start_matches("->").parse().unwrap();
            Ins::Replace(from, to)
        }
        s => Ins::Append(s.trim_matches('[').trim_matches(']').parse().unwrap())
    }
}

fn ins_to_string(ins: Ins) {
    match ins {
        Ins::Mult(n) => println!("Mult({n})"),
        Ins::Div(n) => println!("Div({n})"),
        Ins::Append(n) => println!("Append({n})"),
        Ins::Replace(n, m) => println!("Replace({n}, {m})"),
        Ins::Oct => println!("Oct"),
        Ins::Bksp => println!("Bksp"),
    }
}

fn apply(i: &Ins, acc: u64) -> u64 {
    match *i {
        Ins::Mult(n) => (n as u64) * acc,
        Ins::Div(n) => acc / (n as u64),
        Ins::Append(n) => 
            (acc.to_string() + n.to_string().as_str())
            .parse()
            .unwrap(),
        Ins::Replace(n, m) => 
            acc
            .to_string()
            .replace(n.to_string().as_str(), m.to_string().as_str())
            .parse()
            .unwrap(),
        Ins::Oct => format!("{acc:o}").parse().unwrap(),
        Ins::Bksp => (String::from("0") + acc
            .to_string().as_str())
            .strip_suffix(char::is_numeric)
            .unwrap()
            .parse()
            .unwrap(), // can be 0, if we try to strip 0
    }
}

fn apply2(i: &Ins, acc: u64) -> u64 {
    let a = match *i {
        Ins::Mult(n) => (n as u64) * acc,
        Ins::Div(n) => acc / (n as u64),
        Ins::Append(n) => 
            (acc.to_string() + n.to_string().as_str())
            .parse()
            .unwrap(),
        Ins::Replace(n, m) => 
            acc
            .to_string()
            .replace(n.to_string().as_str(), m.to_string().as_str())
            .parse()
            .unwrap(),
        Ins::Oct => format!("{acc:o}").parse().unwrap(),
        Ins::Bksp => (String::from("0") + acc
            .to_string().as_str())
            .strip_suffix(char::is_numeric)
            .unwrap()
            .parse()
            .unwrap(), // can be 0, if we try to strip 0
    };
    if a.to_string().len() > 4 {
        println!("too large: {a}");
        acc
    } else {
        a
    }
}

fn numbers_reached(ins: &Vec<Ins>, acc: u64, depth: usize, choices: Vec<Ins>, seen: &mut HashSet<u64>) -> u64 {
    if depth >= 3 {
        if seen.insert(acc) {
        // println!("bottomed with {choices:?} = {acc}");
        return acc
        }
        return 0
    }
    let nums: HashSet<u64> = ins
        .iter()
        .map(|i| {
            let mut nchoices = choices.clone(); 
            nchoices.push(i.clone());
            numbers_reached(ins, apply(i, acc), depth+1, nchoices, seen)
        })
        .collect();
    // // if depth == 0 {
    // //     nums.iter()
    // //         .inspect(|n| println!("{n}"))
    // //         .count();
    // // }
    nums.iter()
        .sum()
}
fn numbers_reached2(ins: &Vec<Ins>, acc: u64, choices: Vec<Ins>, seen: &mut HashSet<u64>) -> u64 {
    if !seen.insert(acc) {
        // println!("bottomed with {choices:?} = {acc}");
        return 0
    }
    let nums: HashSet<u64> = ins
        .iter()
        .map(|i| {
            let mut nchoices = choices.clone(); 
            nchoices.push(i.clone());
            numbers_reached2(ins, apply2(i, acc), nchoices, seen)
        })
        .collect();
    let res: u64 = nums.iter()
        .sum();
    res + acc
}

fn part1(_input: &str) -> u64 {
    let mut seen = HashSet::new();
    numbers_reached(&_input
                .split(' ')
                .map(convert_to_ins)
                .collect(), 0, 0, Vec::new(), &mut seen
    )
}

fn part2(_input: &str) -> u64 {
    let mut seen = HashSet::new();
    numbers_reached2(&_input
                .split(' ')
                .map(convert_to_ins)
                .collect(), 0, Vec::new(), &mut seen
    )
}

fn main() {
    let input = std::fs::read_to_string("inputs/day05.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
