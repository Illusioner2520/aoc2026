use std::fs;
use std::collections::HashMap;

fn main() {
    let contents = fs::read_to_string("day01.txt").unwrap();
    let str_numbers: Vec<&str> = contents.split("\r\n").collect();
    let numbers: Vec<i32> = str_numbers.into_iter().map(|str| str.parse().unwrap()).collect();
    let mut map = HashMap::new();
    for num in &numbers {
        if let Some(val) = map.get(num) {
            map.insert(*num, val + 1);
        } else {
            map.insert(*num, 1);
        }
    }
    let mut max_numbers = vec![0, 0, 0];
    let mut min_numbers = vec![0, 0, 0];
    let mut max_frequency = vec![0, 0, 0];
    let mut min_frequency = vec![100, 100, 100];
    for (num, amount) in &map {
        for i in (0..=2).rev() {
            if amount > &max_frequency[i] {
                max_frequency.insert(i + 1, *amount);
                max_numbers.insert(i + 1, *num);
                max_frequency.remove(0);
                max_numbers.remove(0);
                break;
            }
        }
        for i in (0..=2).rev() {
            if amount < &min_frequency[i] {
                min_frequency.insert(i + 1, *amount);
                min_numbers.insert(i + 1, *num);
                min_frequency.remove(0);
                min_numbers.remove(0);
                break;
            }
        }
    }
    let part1 = max_numbers[0] * max_numbers[1] * max_numbers[2];
    let part2 = min_numbers[0] * min_numbers[1] * min_numbers[2];
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}