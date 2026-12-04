use std::fs;

fn main() {
    let content = fs::read_to_string("day03.txt").unwrap();
    let grid: Vec<&str> = content.split_whitespace().collect();
    let mut trees: Vec<Coord> = Vec::new();
    let mut part1count = 0;
    let mut part2count = 0;
    for y in 0..grid.len() {
        let line = grid[y];
        for x in 0..line.len() {
            if line.chars().nth(x).unwrap() == '#' {
                trees.push(Coord { x: x as f64, y: y as f64 })
            }
        }
    }
    for i in 0..trees.len() {
        for j in (i+1)..trees.len() {
            let (c3, c4) = get_corners(trees[i], trees[j]);
            if !is_valid_location(c3, grid.len() as f64) || !is_valid_location(c4, grid.len() as f64) {
                continue;
            }
            if grid[c3.y as usize].chars().nth(c3.x as usize).unwrap() == '#'
            && grid[c4.y as usize].chars().nth(c4.x as usize).unwrap() == '#' {
                part2count += 1;
                if c4.y - c3.y == c4.x - c3.x {
                    part1count += 1;
                }
            }
        }
    }
    println!("Part 1: {}", part1count);
    println!("Part 2: {}", part2count / 2);
}

fn get_corners(corner1: Coord, corner2: Coord) -> (Coord, Coord) {
    let centerx = (corner1.x + corner2.x) / 2.0;
    let centery = (corner1.y + corner2.y) / 2.0;
    let xoffset = corner1.x - centerx;
    let yoffset = corner1.y - centery;
    let corner3 = Coord {
        y: centery + xoffset,
        x: centerx - yoffset
    };
    let corner4 = Coord {
        y: centery - xoffset,
        x: centerx + yoffset
    };
    (corner3, corner4)
}

fn is_valid_location(loc: Coord, max: f64) -> bool {
    if loc.x % 1.0 != 0.0 || loc.y % 1.0 != 0.0 {
        return false;
    }
    if loc.x < 0.0 || loc.y < 0.0 {
        return false;
    }
    if loc.x >= max || loc.y >= max {
        return false;
    }
    return true;
}

#[derive(Copy, Clone, Debug)]
struct Coord {
    x: f64,
    y: f64
}