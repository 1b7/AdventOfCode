use std::collections::HashMap;

fn main() {
    let program = include_str!("../../../input/02").trim();
    let mut map = HashMap::new();

    for c in program.chars() {
        match map.get_mut(&c) {
            Some(v) => { *v += 1; },
            None => { map.insert(c, 1); }
        }
    }

    let mut revised_program = String::new();
    for k in "rvbgyo".chars() {
        revised_program.push_str(&k.to_string().repeat(*map.get(&k).unwrap_or(&0) as usize));
    }

    println!("Part 1: {}", execute(program));
    println!("Part 2: {}", execute(&revised_program));
}

fn execute(program: &str) -> usize {
    let mut world = "roygbv".chars().cycle().skip(1);

    let mut dist = 0;
    for c in program.chars() {
        loop {
            let next = world.next().unwrap();
            dist += 1;
            if c == next { break; }
        }
    }

    dist
}
