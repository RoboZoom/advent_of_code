use crate::utilities::read_lines;
use std::str::FromStr;
use std::{collections::HashMap, path::Path};
use std::{fmt, format};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MWOp {
    Append(i32),
    Multiply(i32),
    FloorDivide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParseMWOpError {
    MissingBrackets,
    UnknownInstruction(String),
}

impl fmt::Display for ParseMWOpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseMWOpError::MissingBrackets => {
                write!(f, "instruction must be enclosed in '[' and ']'")
            }
            ParseMWOpError::UnknownInstruction(s) => {
                write!(f, "unrecognized instruction: '{}'", s)
            }
        }
    }
}

impl std::error::Error for ParseMWOpError {}

impl FromStr for MWOp {
    type Err = ParseMWOpError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or(ParseMWOpError::MissingBrackets)?;

        let to_digit = |b: &u8| (*b - b'0') as i32;

        match inner.as_bytes() {
            [d] if d.is_ascii_digit() => Ok(MWOp::Append(to_digit(d))),
            [b'*', d] if d.is_ascii_digit() => Ok(MWOp::Multiply(to_digit(d))),
            [b'\\', d] if d.is_ascii_digit() => Ok(MWOp::FloorDivide(to_digit(d))),
            [a, b'-', b'>', b] if a.is_ascii_digit() && b.is_ascii_digit() => {
                Ok(MWOp::Replace(to_digit(a), to_digit(b)))
            }
            b"oct" => Ok(MWOp::Octal),
            b"bkspc" => Ok(MWOp::Backspace),
            _ => Err(ParseMWOpError::UnknownInstruction(inner.to_string())),
        }
    }
}

pub fn d5_a(real: bool) {
    let file_name = if real { "d5_real.txt" } else { "d5_test.txt" };
    let file_path: std::path::PathBuf = Path::new("assets/2026").join(file_name);
    let mut instrs: Vec<Option<MWOp>> = Vec::new();
    let mut solution_hash: HashMap<i32, i32> = HashMap::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                instrs = line.split(' ').map(parse_instruction).collect();
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let collected_instrs: Vec<MWOp> = instrs
        .into_iter()
        .collect::<Option<_>>()
        .expect("Invalid Instruction");

    get_sol_space(&mut solution_hash, 0, 3, &collected_instrs);
    let sum: i32 = solution_hash.keys().sum();

    println!("Day 5 Result (Part I) - {sum}")
}

pub fn d5_b(real: bool) {
    let file_name = if real { "d5_real.txt" } else { "d5_test.txt" };
    let file_path: std::path::PathBuf = Path::new("assets/2026").join(file_name);
    let mut instrs: Vec<Option<MWOp>> = Vec::new();
    let mut solution_hash: HashMap<i32, i32> = HashMap::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                instrs = line.split(' ').map(parse_instruction).collect();
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let collected_instrs: Vec<MWOp> = instrs
        .into_iter()
        .collect::<Option<_>>()
        .expect("Invalid Instruction");

    get_sol_space_2(&mut solution_hash, 0, 3, &collected_instrs);
    let sum: i32 = solution_hash.keys().sum();

    println!("Day 5 Result (Part II) - {sum}")
}

fn parse_instruction(raw: &str) -> Option<MWOp> {
    let inner = raw.strip_prefix('[')?.strip_suffix(']')?;
    let to_digit = |b: &u8| (*b - b'0') as i32;

    match inner.as_bytes() {
        [d] if d.is_ascii_digit() => Some(MWOp::Append(to_digit(d))),
        [b'*', d] if d.is_ascii_digit() => Some(MWOp::Multiply(to_digit(d))),
        [b'/', d] if d.is_ascii_digit() => Some(MWOp::FloorDivide(to_digit(d))),
        [a, b'-', b'>', b] if a.is_ascii_digit() && b.is_ascii_digit() => {
            Some(MWOp::Replace(to_digit(a), to_digit(b)))
        }
        b"oct" => Some(MWOp::Octal),
        b"bksp" => Some(MWOp::Backspace),
        _ => {
            println!("This string failed parsing: {raw}");
            None
        }
    }
}

fn get_sol_space(
    h: &mut HashMap<i32, i32>,
    current_value: i32,
    total_steps: i32,
    instrs: &Vec<MWOp>,
) {
    //Check Repetition

    let filtered_instrs = instrs.iter().filter(|i| is_valid_instr(i, &current_value));
    let next_steps = total_steps - 1;

    for i in filtered_instrs {
        let new_value = apply_instr(i, &current_value);
        let should_iterate = h.get(&new_value).map_or(true, |v| *v < next_steps);

        if should_iterate {
            h.insert(new_value, next_steps);
            if next_steps > 0 {
                get_sol_space(h, new_value, next_steps, instrs)
            }
        }
    }
}

fn get_sol_space_2(
    h: &mut HashMap<i32, i32>,
    current_value: i32,
    total_steps: i32,
    instrs: &Vec<MWOp>,
) {
    //Check Repetition

    let filtered_instrs = instrs.iter().filter(|i| is_valid_instr(i, &current_value));
    let next_steps = total_steps - 1;

    for i in filtered_instrs {
        let new_value = truncate_apply(i, &current_value);
        let should_iterate = !h.contains_key(&new_value);

        if should_iterate {
            h.insert(new_value, next_steps);
            get_sol_space_2(h, new_value, next_steps, instrs);
            
        }
    }
}

fn is_valid_instr(instr: &MWOp, current_value: &i32) -> bool {
    match instr {
        MWOp::Append(_x) => true,
        MWOp::Backspace => current_value.to_string().len() > 1,
        MWOp::FloorDivide(_x) => *current_value != 0,
        MWOp::Octal => *current_value != 0,
        MWOp::Multiply(_x) => *current_value != 0,
        MWOp::Replace(a, _b) => {
            let val_str = current_value.to_string();
            let a_str = a.to_string();
            return val_str.contains(&a_str);
        }
    }
}

fn truncate_apply(instr: &MWOp, current_value: &i32) -> i32 {
    let new_value = apply_instr(instr, current_value);
    if new_value.to_string().len() > 4 {
        return *current_value;
    }
    else {
        return new_value;
    }
}

fn apply_instr(instr: &MWOp, current_value: &i32) -> i32 {
    match instr {
        MWOp::Append(x) => {
            if *current_value == 0 {
                return *x;
            } else {
                let val_str = current_value.to_string();
                let app_str = x.to_string();
                return format!("{val_str}{app_str}")
                    .parse()
                    .unwrap_or_else(|_e| {
                    panic!("(Append) - {val_str} -> {app_str} String Concatenation did not return integer!")    
                    });
            }
        }
        MWOp::Backspace => {
            let s = current_value.to_string();
            return s[..s.len() - 1]
                .parse()
                .expect("String BKSPC didn't parse into a number!");
        }
        MWOp::FloorDivide(d) => {
            return current_value.div_euclid(*d);
        }
        MWOp::Octal => format!("{:o}", current_value).parse().unwrap(),
        MWOp::Multiply(x) => current_value * x,
        MWOp::Replace(a, b) => {
            let val_str = current_value.to_string();
            let a_str = a.to_string();
            let b_str = b.to_string();
            val_str
                .replace(&a_str, &b_str)
                .parse()
                .expect("Replacement did not produce an integer!?")
        }
    }
}
