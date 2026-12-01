use std::collections::HashMap;
fn get_counts(input: &str) -> HashMap<i32, i32> {
    let mut counts = HashMap::new();

    for num in input.split("\n") {
        let n: i32 = num.parse().unwrap_or(-1);
        if n != -1 { // if not error
            counts.insert(n, 
                counts.get(&n).unwrap_or(&0) + 1
            );
        }
    }
    counts
}

fn part1(_input: &str) -> i32 {
    let counts = get_counts(_input);

    // most common
    let mut max1: (&i32, &i32) = (&-1, &0);
    for (k,v) in &counts {
        if v > max1.1 {
            max1 = (k,v);
        } 
    }
    // secondmost common
    let mut max2: (&i32, &i32) = (&-1, &0);
    for (k,v) in &counts {
        if k != max1.0 && v > max2.1 {
            max2 = (k,v);
        } 
    }
    let mut max3: (&i32, &i32) = (&-1, &0);
    for (k,v) in &counts {
        if k != max1.0 && k != max2.0 && v > max3.1 {
            max3 = (k,v);
        } 
    }
    max1.0 * max2.0 * max3.0
}

fn part2(_input: &str) -> i32 {
    let counts = get_counts(_input);
    // least common
    let mut min1: (&i32, &i32) = (&-1, &i32::MAX);
    for (k,v) in &counts {
        if v < min1.1 {
            min1 = (k,v);
        } 
    }
    // secondleast common
    let mut min2: (&i32, &i32) = (&-1, &i32::MAX);
    for (k,v) in &counts {
        if k != min1.0 && v < min2.1 {
            min2 = (k,v);
        } 
    }
    let mut min3: (&i32, &i32) = (&-1, &i32::MAX);
    for (k,v) in &counts {
        if k != min1.0 && k != min2.0 && v < min3.1 {
            min3 = (k,v);
        } 
    }
    min1.0 * min2.0 * min3.0
}

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = 
       "57\n\
        57\n\
        55\n\
        57\n\
        76\n\
        78\n\
        57\n\
        45\n\
        43\n\
        78\n\
        43\n\
        76\n\
        43\n\
        78\n\
        57\n\
        45\n\
        57\n\
        76\n\
        43\n\
        43\n\
        76";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
