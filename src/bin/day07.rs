use std::collections::{HashMap, HashSet};
use regex::regex;
use z3::{Solver, ast::Real};

#[derive(Debug, Eq, Hash, PartialEq,Clone)]
enum Location {
    LiteralLoc(isize, isize),
    RelativeLoc(isize, isize, String),
    Between(String, String),
}

fn has_key(key: &String, locs: &HashSet<Location>) -> bool {
    for loc in locs.iter() {
        match loc {
            Location::LiteralLoc(_,_) => (),
            Location::RelativeLoc(_,_,rloc) => if rloc == key {return true},
            Location::Between(loc1,loc2) => if loc1 == key || loc2 == key {return true},
        }
    }
    false
}

fn parse_input(input: &str) -> (HashMap<String, HashSet<Location>>, HashMap<String, (Real,Real)>) {
    let mut res: HashMap<String, HashSet<Location>> = HashMap::new();
    let mut vars: HashMap<String, _> = HashMap::new();
    for line in input.lines() {
        let loc_of = String::from(&regex!(r"(^.+?)\s").captures(line).unwrap()[1]);
        println!("{loc_of}");
        let lit_re = regex!(r".* is at (\d+?),(\d+?)$");
        let rel_re = regex!(r".* is ([+|-]\d+?),([+|-]\d+?) from (\w+?)$");
        let btw_re = regex!(r".* is between (\w+?) and (\w+?)$");

        vars.insert(loc_of.clone(), (Real::fresh_const((loc_of.clone() + "_x").as_str()), Real::fresh_const((loc_of.clone() + "_y").as_str())));

        let loc = 
        match line {
            s if lit_re.is_match(s) => {
                let caps = lit_re.captures(s).unwrap();
                Location::LiteralLoc(caps[1].parse().unwrap(), caps[2].parse().unwrap())
            },
            s if rel_re.is_match(s) => {
                let caps = rel_re.captures(s).unwrap();
                let from = String::from(&caps[3]);
                if !vars.contains_key(&from) {
                    vars.insert(from.clone(), (Real::fresh_const((from.clone() + "_x").as_str()), Real::fresh_const((from.clone() + "_y").as_str())));
                };
                Location::RelativeLoc(caps[1].parse().unwrap(), caps[2].parse().unwrap(), from)
            },
            s => {
                let caps = btw_re.captures(s).unwrap();
                let from1 = String::from(&caps[1]);
                let from2 = String::from(&caps[2]);
                if !vars.contains_key(&from1) {
                    vars.insert(from1.clone(), (Real::fresh_const((from1.clone() + "_x").as_str()), Real::fresh_const((from1.clone() + "_y").as_str())));
                };
                if !vars.contains_key(&from2) {
                    vars.insert(from2.clone(), (Real::fresh_const((from2.clone() + "_x").as_str()), Real::fresh_const((from2.clone() + "_y").as_str())));
                };
                Location::Between(from1,from2)
            },

        };

        println!("{loc:?}");
        res.entry(loc_of).or_default().insert(loc);
    }
    (res, vars)
}

fn discard(loc: &Location, visited: &HashSet<String>) -> bool {
    match loc {
        Location::LiteralLoc(_,_) => false,
        Location::RelativeLoc(_,_,rloc) => visited.contains(rloc),
        Location::Between(loc1,loc2) => visited.contains(loc1) || visited.contains(loc2),
    }
}

fn backtack_step(key: &String, nloc: &String, rel: &HashSet<Location>, locations: & HashMap<String, HashSet<Location>>, visited: &mut HashSet<String>) -> Option<(isize, isize)> {
            println!("But {nloc} has {rel:?}");
            let (x1, y1) = get_loc(nloc, locations, visited)?;
            for l in rel.iter() {
                match l {
                    Location::RelativeLoc(x2,y2,l) => if l == key {return Some((x1 - x2, y1 - y2))},
                    Location::Between(l1,l2) => {
                        if l1 == key {
                            let (x2, y2) = get_loc(l2, locations, visited)?;
                            return Some((2*x1 - x2, 2*y1 - y2))
                        } 
                        if l2 == key {
                            let (x2, y2) = get_loc(l1, locations, visited)?;
                            return Some((2*x1 - x2, 2*y1 - y2))
                        }
                    },
                    Location::LiteralLoc(_,_) => (),
                }
            }
            println!("wtf");
            None
}

fn backtrack(key: &String, locations: & HashMap<String, HashSet<Location>>, visited: &mut HashSet<String>) -> Option<(isize, isize)> {
    println!("not found for {key}");
    println!("visited = {visited:?}");

    // visited.insert(key.clone());
    let mut nvisited = visited.clone();
    locations.iter().filter(|(k, v)| has_key(key, v) /*&& !visited.contains(*k)*/).map(|(nloc,rel)| {
        backtack_step(key, nloc, rel, locations, &mut nvisited)
    }).next()?
}

fn get_loc(key: &String, locations: & HashMap<String, HashSet<Location>>, visited: &mut HashSet<String>) -> Option<(isize, isize)> {
    println!("looking for {key}");
    if visited.contains(&key.clone()) {
        println!("get_loc skipped {key}");
        return None;
    }
    let ls = locations.get(key);
    visited.insert(key.clone());
    // println!("locations = ");
    // println!("{locations:?}");
    match ls {
        None => backtrack(key, locations, visited),
        Some(l) => {
            println!("Found {l:?} for key");
            let nvisited = visited.clone();
            for opt_loc in l.iter()/*.filter(|loc| !discard(loc, &nvisited))*/.map(|loc| { println!("  looking at {loc:?}"); match loc {
                Location::LiteralLoc(x,y) => Some((*x,*y)),
                Location::RelativeLoc(x1,y1,loc) => {
                    let (x2, y2) = get_loc(loc, locations, visited)?;
                    Some((x2+x1, y2+y1))
                },
                Location::Between(loc1, loc2) => {
                    let (x1, y1) = get_loc(loc1, locations, visited)?;
                    let (x2, y2) = get_loc(loc2, locations, visited)?;
                    Some(((x1+x2)/2, (y1+y2)/2))
                },
                /*
                */
            }})
            {
                match opt_loc {
                    Some(l) => return Some(l),
                    None => {
                        match backtrack(key, locations, &mut nvisited.clone()) {
                            Some(l) => return  Some(l),
                            None => ()
                        }
                        ()
                    },
                }
            }
            None
        },
    }
}

fn part1(_input: &str) -> (isize, isize) {
    let (locations, _) = parse_input(_input);
    get_loc(&String::from("SHOVEL"), &locations, &mut HashSet::new()).unwrap()
}

fn expand_step(locations: & HashMap<String, HashSet<Location>>, known: &HashMap<String, (isize, isize)>) -> HashMap<String, (isize, isize)> {
    let mut res = HashMap::new();
    for (key, locs) in locations.iter() {
        for loc in locs.iter() {
            match loc {
                Location::LiteralLoc(x,y) => {res.insert(key.clone(), (*x, *y));},
                Location::RelativeLoc(x1,y1,l) => {
                    if known.contains_key(l) {
                        let (x2,y2) = known.get(l).unwrap();
                        res.insert(key.clone(), (x1+x2, y1+y2));
                    } 
                    if known.contains_key(key) {
                        let (x2,y2) = known.get(key).unwrap();
                        res.insert(l.clone(), (x1+x2, y1+y2));
                    }
                },
                Location::Between(l1,l2) =>{
                    if known.contains_key(l1) && known.contains_key(l2) {
                        let (x1,y1) = known.get(l1).unwrap();
                        let (x2,y2) = known.get(l2).unwrap();
                        res.insert(key.clone(), ((x1+x2)/2, (y1+y2)/2));
                    } 
                    if known.contains_key(key) && known.contains_key(l1) {
                        let (x1,y1) = known.get(key).unwrap();
                        let (x2,y2) = known.get(l1).unwrap();
                        res.insert(l2.clone(), (2*x1-x2, 2*y1-y2));
                    } 
                    if known.contains_key(key) && known.contains_key(l2) {
                        let (x1,y1) = known.get(key).unwrap();
                        let (x2,y2) = known.get(l2).unwrap();
                        res.insert(l1.clone(), (2*x1-x2, 2*y1-y2));
                    }
                },
            };
        }
    }
    // other kinds of expansion also possible - 
    let all_specs: HashSet<(String, Location)> = locations
        .iter()
        .flat_map(|(k, v)| 
            v.iter()
             .map(|v| (k.clone(),v.clone())))
        .collect();
    for (key, locs) in locations.iter() {
        for loc in locs.iter() {
            if let Location::Between(l1, l2) = loc {
                for osp in all_specs.iter() {
                    if let (k, Location::Between(l3,l4)) = osp {
                        if l1 == l3 && l2 == l4 && known.contains_key(k) {
                            let (x,y) = known.get(k).unwrap();
                            res.insert(key.clone(), (*x,*y));
                        }
                        if key == k && l1 == l3 && known.contains_key(l4) {
                            let (x,y) = known.get(l4).unwrap();
                            res.insert(l2.clone(), (*x,*y));
                        }
                        if key == k && l2 == l4 && known.contains_key(l3) {
                            let (x,y) = known.get(l3).unwrap();
                            res.insert(l1.clone(), (*x,*y));
                        }
                    }
                }

            }

        }
    }
    res
}

fn expand(locations: & HashMap<String, HashSet<Location>>) -> HashMap<String, (isize, isize)> {
    let mut prev = HashMap::new();
    let mut next = expand_step(locations, &prev);
    while next.len() > prev.len() {
        // println!("---");
        // println!("{prev:?}");
        // println!("{next:?}");
        prev = next;
        next = expand_step(locations, &prev);
    }
    // println!("---");
    // println!("{prev:?}");
    // println!("{next:?}");
    prev
}

fn use_z3(locations: & HashMap<String, HashSet<Location>>, vars: &HashMap<String, (Real, Real)>) -> (i64, i64) {
    let all_specs: HashSet<(String, Location)> = locations
        .iter()
        .flat_map(|(k, v)| 
            v.iter()
             .map(|v| (k.clone(),v.clone())))
        .collect();
    let solver = Solver::new();
    for (key, spec) in all_specs.iter() {
        let (xvar, yvar) = vars.get(key).unwrap();
        match spec {
            Location::Between(l1, l2) => {
                let (l1xvar,l1yvar) = vars.get(l1).unwrap();
                let (l2xvar,l2yvar)  = vars.get(l2).unwrap();
                solver.assert((l1xvar + l2xvar).eq(xvar* Real::from_rational(2, 1)));
                solver.assert((l1yvar + l2yvar).eq(yvar* Real::from_rational(2, 1)));
                // z = floor((a+b)/2)  <=>  2z <= a+b <= 2z+1
                // solver.assert((&(l1xvar + l2xvar)).ge(&(xvar * 2)));
                // solver.assert((&(l1xvar + l2xvar)).le(&(xvar * 2 + 1)));
                // solver.assert((&(l1yvar + l2yvar)).ge(&(yvar * 2)));
                // solver.assert((&(l1yvar + l2yvar)).le(&(yvar * 2 + 1)));
            },
            Location::RelativeLoc(x,y,l) => {
                let (lxvar, lyvar) = vars.get(l).unwrap();
                solver.assert((lxvar + Real::from_rational(*x as i64, 1)).eq(xvar));
                solver.assert((lyvar + Real::from_rational(*y as i64, 1)).eq(yvar));
            },
            Location::LiteralLoc(x,y) => {
                solver.assert((xvar).eq((Real::from_rational(*x as i64, 1))));
                solver.assert((yvar).eq((Real::from_rational(*y as i64, 1))));
            },
        }
    }

    // let (sx, sy) = vars.get(&String::from("SHOVEL")).unwrap();
    // solver.assert((sx).eq(19811));
    // solver.assert((sy).eq(18879));
    let (x, y) = vars.get(&String::from("X")).unwrap();
    let solution = solver.solutions(vec![x,y], false).take(6).next().unwrap();
    let solution: Vec<(i64,i64)> = solution.iter().map(Real::as_rational).map(Option::unwrap).collect();

    println!("{solution:?}");

    todo!()
    // (solution[0], solution[1])

        // for (i, k) in idxs.iter().enumerate() {
        //     if *k == "X" {
        //         println!("solution for {k} = {},{}", solution[2*i], solution[2*i+1])
        //     }
        // }

}

fn part2(_input: &str) -> (i64,i64) {
    let (locations, vars) = parse_input(_input);
    use_z3(&locations, &vars)
        /*
    let known = expand(&locations);
    let res = known.get(&String::from("X"));
    let mut list: Vec<&String> = known.keys().collect();
    list.sort();
    println!("{list:?}");
    println!("res = {res:?}");
    *res.unwrap()
    // get_loc(&String::from("X"), &locations, &mut HashSet::new()).unwrap()
// */
}

fn main() {
    let input = std::fs::read_to_string("inputs/day07.txt").unwrap();
    let (x1,y1) = part1(&input);
    let (x2,y2) = part2(&input);
    println!("part 1: {},{}", x1,y1);
    println!("part 2: {},{}", x2, y2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = 
"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
A is +0,-0 from X
SHOVEL is between G and C
D is between E and B";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), (10185,13797));
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), (10185,13797));
    }
}
