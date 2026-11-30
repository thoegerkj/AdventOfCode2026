#!/usr/bin/env python3
"""Create the Advent of Code day files for a Cargo project.

Run from the project root (next to Cargo.toml):

    python3 scaffold.py          # days 1..12
    python3 scaffold.py 25       # days 1..25

Existing files are never overwritten, so it is safe to re-run.
"""

import sys
from pathlib import Path

TEMPLATE = """\
fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day__DAY__.txt").unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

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
"""


def write_if_missing(path: Path, content: str) -> bool:
    if path.exists():
        return False
    path.write_text(content)
    return True


def main() -> None:
    days = int(sys.argv[1]) if len(sys.argv) > 1 else 12

    if not Path("Cargo.toml").exists():
        sys.exit("No Cargo.toml here, run this from the project root.")

    bin_dir = Path("src/bin")
    inputs_dir = Path("inputs")
    bin_dir.mkdir(parents=True, exist_ok=True)
    inputs_dir.mkdir(exist_ok=True)

    for day in range(1, days + 1):
        created = write_if_missing(
            bin_dir / f"day{day:02}.rs", TEMPLATE.replace("__DAY__", f"{day:02}")
        )
        write_if_missing(inputs_dir / f"day{day:02}.txt", "")
        print(f"day{day:02}: {'created' if created else 'already exists, skipped'}")

    # Puzzle inputs shouldn't be published, so keep them out of git.
    gitignore = Path(".gitignore")
    lines = gitignore.read_text().splitlines() if gitignore.exists() else []
    if "inputs/" not in lines:
        lines.append("inputs/")
        gitignore.write_text("\n".join(lines) + "\n")
        print("added inputs/ to .gitignore")


if __name__ == "__main__":
    main()
