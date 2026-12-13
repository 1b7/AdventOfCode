use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Push(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
    NoOp
}

fn main() {
    let instructions: Vec<_> = include_str!("../../../input/05")
        .trim()
        .replace("]", " ")
        .replace("[", " ")
        .split_whitespace()
        .map(parse_instruction)
        .collect();

    println!("Part 1: {}", (p1(&instructions)));

    let mut seen = HashSet::new();
    p2(&instructions, &vec![], &mut seen);
    println!("Part 2: {}", seen.iter().sum::<usize>());
}

fn p1(instructions: &[Instruction]) -> usize {
    let mut seen = HashSet::new();

    for i in 0..instructions.len() {
        for j in 0..instructions.len() {
            for k in 0..instructions.len() {
                let program = vec![instructions[i], instructions[j], instructions[k]];
                let result = execute_program(&program, false);
                seen.insert(result);
            }
        }
    }

    seen.iter().sum()
}

fn p2(instructions: &[Instruction], program: &[Instruction], seen: &mut HashSet<usize>) {
    for &instruction in instructions {
        let mut new_program = program.to_vec();
        new_program.push(instruction);
        let result = execute_program(&new_program, true);
        if !seen.contains(&result) {
            seen.insert(result);
            p2(instructions, &new_program, seen);
        }
    }
}

fn execute_program(instructions: &[Instruction], limit_width: bool) -> usize {
    let mut display = 0;

    for i in instructions {
        let new_value = match i {
            Instruction::Push(n) => {
                display * 10 + n
            }
            Instruction::Mul(n) => {
                display * n
            }
            Instruction::Div(n) => {
                display / n
            }
            Instruction::Replace(m, n) => {
                let s = display.to_string();
                s.replace(&m.to_string(), &n.to_string())
                    .parse()
                    .unwrap()
            }
            Instruction::Oct => {
                format!("{display:o}").parse().unwrap()
            }
            Instruction::Bksp => {
                display / 10
            },
            Instruction::NoOp => { display }
        };

        if !limit_width || new_value < 10_000 {
            display = new_value;
        }
    }

    display
}

fn parse_instruction(instruction: &str) -> Instruction {
    if instruction == "oct" {
        Instruction::Oct
    } else if instruction == "bksp" {
        Instruction::Bksp
    } else if instruction.starts_with("*") {
        let n = instruction.replace("*", "").parse::<usize>().unwrap();
        Instruction::Mul(n)
    } else if instruction.starts_with("/") {
        let n = instruction.replace("/", "").parse::<usize>().unwrap();
        Instruction::Div(n)
    } else if instruction.contains("->") {
        let (l, r) = instruction.split_once("->").unwrap();
        Instruction::Replace(l.parse().unwrap(), r.parse().unwrap())
    } else {
        Instruction::Push(instruction.parse().unwrap())
    }
}
