use std::io;

fn integer_input() -> i32 {
    let mut input_value = String::new();
    io::stdin()
        .read_line(&mut input_value)
        .expect("Failed to read_line");

    match input_value.trim().parse::<i32>(){
        Ok(num) => {
            return num;
        }
        Err(_) => {
            panic!("That wasn't a valid integer!");
        }
    }
}

fn main() {
    let packs = integer_input();

    let mut points_str = String::new();
    io::stdin()
        .read_line(&mut points_str)
        .expect("Failed to read_line");

    let points: Vec<i32> = points_str.split_whitespace()
                                        .map(|w| w.parse::<i32>()
                                        .expect("That wasn't a valid integer!"))
                                        .collect();
    
    let target = integer_input();

    if packs == 0 || points.len() as i32 != packs {
        println!("Invalid Input");
        return;
    }

    let mut pairs = 0;

    for i in 0..points.len() {
        for j in (i + 2)..points.len() {
            if (points[i] + points[j]) == target {
                pairs += 1;
            }
        }
    }

    println!("{pairs}");
}
