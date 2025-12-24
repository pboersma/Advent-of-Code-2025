use std::fs;

static MIN: u16 = 0;
static MAX: u16 = 99;

fn main() {
    let contents = fs::read_to_string("example.txt")
        .expect("Should have been able to read the file");

    let mut begin: u16 = 50;
    let mut password: u32 = 0;

    let mut codes: Vec<String> = contents.lines().map(|s| s.to_string()).collect();

    for code in &mut codes {
        let current_direction: char = match get_direction(&code) {
            Some(direction) => direction,
            None => {
                println!("No direction found.");

                continue;
            }
        };

        let steps: u16 = match get_steps(code) {
            Some(s) => s,
            None => {
                println!("Invalid steps");

                continue;
            }
        };

        if current_direction == 'L' {
            begin = dial_down(begin, steps)
        }

        if current_direction == 'R' {
            begin = dial_up(begin, steps)
        }

        if begin == 0 {
            password += 1;
        }
    }

    println!("The password is: {}", password)
}

fn get_direction(code: &str) -> Option<char> {
    code.chars().next()
}

fn get_steps(code: &str) -> Option<u16> {
    code.get(1..)?.parse::<u16>().ok()
}

fn dial_down(value: u16, steps: u16) -> u16 {
    let range: u16 = (MAX as u16 - MIN as u16) + 1;
    let v: u16 = value as u16;
    let s: u16 = (steps as u16) % range;

    ((v + range - s) % range) as u16
}

fn dial_up(value: u16, steps: u16) -> u16 {
    let range: u16 = (MAX as u16 - MIN as u16) + 1;
    let v: u16 = value as u16;
    let s: u16 = (steps as u16) % range;

    ((v + s) % range) as u16
}