use std::collections::{HashMap, HashSet};
use regex::regex;

fn string_to_graph(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    // add adjacencies
    for l in input.lines() {
        let mut split = l.split('-');
        let i:usize = split
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let mut adj: HashSet<usize> = split
            .next()
            .unwrap()
            .split(',')
            .map(|s| s.parse())
            .map(|s| s.unwrap())
            //.inspect(|a| println!("a = {a}"))
            .collect();
        // add all prev entries
        for &el in graph.entry(i).or_default().iter() {
            adj.insert(el);
        }
        graph.insert(i, adj.clone());
        // add i to all adj
        for j in adj {
            graph.entry(j).or_default().insert(i);
        }
    }

    // optionally print graph
    // for (k,v) in graph.iter() {
    //     println!("{k} -- {v:?}")
    // }

    graph
}

fn find_distances_from<F>(zero: F, graph: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, usize> 
where F: Fn(usize, usize) -> bool
{
    let mut dists = HashMap::new();
    for (&i, adj) in graph.iter() {
        if zero(i, adj.len()) {
            dists.insert(i, 0);
        }
    }
    fn rec_dists(i: usize, dists: &mut HashMap<usize, usize>, graph: &HashMap<usize, HashSet<usize>>) -> usize {
        // println!("Visiting {i}");
        if !dists.contains_key(&i) {
            let mut adj:Vec<&usize> = graph.get(&i).unwrap().iter().collect();
            adj.sort();
            // println!("with neighbours {adj:?}");
            dists.insert(i,usize::MAX);
            let mut min = adj.iter()
                .map(|&&j| rec_dists(j, dists, graph))
                // .inspect(|n| println!(" dist: {n}, "))
                .min()
                .unwrap();
            if min == usize::MAX { min -= 1};
            dists.insert(i,min+1);
        } 
        *dists.get(&i).unwrap()
    }
    
    for l in 1..graph.len() {
        for &i in graph.keys() {
            let d = rec_dists(i, &mut dists, graph);
            dists.insert(i, d);
        }
        for i in graph.keys() {
            if dists[i] > l {
                dists.remove(i);
            }
        }
    }
    dists
}

fn part1(input: &str) -> usize {
    let graph = string_to_graph(input.trim());
    let dist_from_crns: HashMap<usize,usize> = find_distances_from(|_, l| l == 2, &graph);
    let &max = dist_from_crns.values().max().unwrap();
    let (&node, &dist) = dist_from_crns.iter().find(|(_,&d)| d == max).unwrap();
    println!("Found: {node} with distance {dist}");
    node
}

fn part2(input: &str) -> usize {
    let graph = string_to_graph(input.trim());

    let (&c1, _) = graph.iter().find(|(_,v)| v.len() == 2).unwrap();

    let mut grid: Vec<Vec<usize>> = Vec::new();
    let mut added: HashSet<usize> = HashSet::new();

    let mut first_row = vec![c1];
    added.insert(c1);
    for _ in 1..40 {
        let lel = first_row.last().unwrap();
        let adj = graph.get(lel).unwrap();
        println!("adj = {adj:?}");
        let el = adj.iter().find(|n| graph.get(n).unwrap().len() <= 3 && !added.contains(n)).unwrap(); 
        first_row.push(*el);
        added.insert(*el);
    }
    println!("next row = {first_row:?}");
    grid.push(first_row);

    for i in 1..40 {
        let init_element = *graph.get(grid[i-1].first().unwrap()).unwrap()
            .iter()
            .filter(|n| !added.contains(n))
            .inspect(|n| println!("{n}"))
            .next().unwrap();
        println!("{init_element}");
        let mut row = vec![init_element]; 
        added.insert(init_element);

        for j in 1..40 {
            let lel = row.last().unwrap();
            let adj = graph.get(lel).unwrap();
            println!("adj = {adj:?}");
            let el = adj.iter().find(|n| graph.get(n).unwrap().contains(&grid[i-1][j]) && !added.contains(n)).unwrap(); 
            row.push(*el);
            added.insert(*el);
        }
        println!("next row = {row:?}");
        grid.push(row);

    }

    for i in 0..40 {
        for j in 0..40 {
            if grid[i][j] == 1 {println!("1 found! at {i},{j}")}
            if grid[i][j] == 2 {println!("2 found! at {i},{j}")}
            if grid[i][j] == 3 {println!("3 found! at {i},{j}")}
            if grid[i][j] == 2026 {println!("2026 found! at {i},{j}")}
        }
    }
    todo!()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day06.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "enable once part 2 is unlocked"]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
