fn fits<'a>(barcode: &[char],ins: &'a mut[char]) -> (bool, &'a [char]) {
    println!("fits called with barcode = {:?} and ins = {:?}", barcode, ins);
    // base case
    if barcode.len() < ins.len() {
        let mut res = true;
        for (i, &c) in barcode.iter().enumerate() {
            if ins[i] == '?' {ins[i] = c};
            res = res && (c == '?' || ins[i] == c);
        }
        return (res, ins)
    };
    // recursion
    let mut res = true;
    for i in 0..ins.len() {
        let c = barcode[i];
        if ins[i] == '?' {ins[i] = c} 
        res = res && ( c == '?' ||ins[i] == barcode[i]);
    }
    if res {
        fits(&barcode[ins.len()..], ins)
    } else {
        (false, ins)
    }
}

fn print_ins(barcode: &[char]) -> u64 {
    let n = barcode.len();
    for i in 1..n+1 {
        let mut ins = Vec::new();
        for &c in barcode.iter().take(i) {
            ins.push(c);
        }
        let (fits, fins) = fits(barcode, &mut ins);
        if fits {
            println!("found working pattern: {:?}", fins);
            println!("for: {:?}", barcode);
            println!("...");
            return i as u64;
        }
    }
    println!("{:?}", barcode);
    panic!("not found???")
}
fn part1(_input: &str) -> u64 {
    let mut res = 0;
    for line in _input.trim().lines() {
        let mut barcode = Vec::new();
        for c in line.chars() {
            barcode.push(c);
        }
        res += print_ins(&barcode);
    }
    res
}

fn part2(_input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day04.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = 
"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    const EXAMPLE2: &str = 
"o??yy?";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 16);
    }
    #[test]
    fn example2() {
        assert_eq!(part1(EXAMPLE2), 5);
    }

    #[test]
    #[ignore = "enable once part 2 is unlocked"]
    fn example3() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
