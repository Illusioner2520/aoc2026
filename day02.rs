use std::fs;

fn main() {
    let contents = fs::read_to_string("day02.txt").unwrap();
    println!("Part 1: {}", get_distance(&contents));
    let mut chars: Vec<char> = contents.chars().collect();
    chars.sort_by(|a,b| {
        get_part2_numerical_value(a).cmp(&get_part2_numerical_value(b))
    });
    let sorted: String = chars.into_iter().collect(); 
    println!("Part 2: {}", get_distance(&sorted));
}

fn get_part2_numerical_value(c: &char) -> i32 {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 6
    }
}

fn get_distance(s: &str) -> i32 {
    let mut location = 0;
    for letter in s.chars() {
        let cur_color = location % 6;
        let mut new_color = match letter {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 6
        };
        if new_color <= cur_color {
            new_color += 6;
        }
        location += new_color - cur_color;
    }
    location
}