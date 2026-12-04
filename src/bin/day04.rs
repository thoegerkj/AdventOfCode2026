fn fits<'a>(barcode: &[char],ins: &'a mut[char]) -> (bool, &'a [char]) {
    // println!("fits called with barcode = {:?} and ins = {:?}", barcode, ins);
    // base case
    if barcode.len() < ins.len() {
        for (i, &c) in barcode.iter().enumerate() {
            if ins[i] == '?' {ins[i] = c};
            if !(c == '?' ||ins[i] == barcode[i]) {return (false, ins)};
        }
        return (true, ins)
    };
    // recursion
    for i in 0..ins.len() {
        let c = barcode[i];
        if ins[i] == '?' {ins[i] = c} 
        if !(c == '?' ||ins[i] == barcode[i]) {return (false, ins)};
    }
    fits(&barcode[ins.len()..], ins)
}

fn print_ins(barcode: &[char]) -> u64 {
    let n = barcode.len();
    for i in 1..=n {
        let mut ins = barcode[..i].to_vec();
        let (fits, fins) = fits(barcode, &mut ins);
        if fits {
            println!("found working pattern: {:?}", fins);
            //println!("for: {:?}", barcode);
            //println!("...");
            return i as u64;
        }
    }
    println!("{:?}", barcode);
    panic!("not found???")
}
fn part1(_input: &str) -> u64 {
    // let mut res = 0;
    // for line in _input.trim().lines() {
    //     let mut barcode = Vec::new();
    //     for c in line.chars() {
    //         barcode.push(c);
    //     }
    //     res += print_ins(&barcode);
    // }
    // res
    _input.trim()
          .lines()
          .map( |line| {
              let mut barcode = Vec::new();
              for c in line.chars() {
                  barcode.push(c);
              }
              print_ins(&barcode)
            })
          .sum()
}

fn part2(_input: &str) -> u64 {
    let res: String = _input.trim().lines().collect();
    part1(&res)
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
    const EXAMPLE3: &str =
"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 16);
    }
    #[test]
    fn example2() {
        assert_eq!(part1(EXAMPLE2), 5);
    }

    #[test]
    fn example3() {
        assert_eq!(part2(EXAMPLE3), 16);
    }
}
