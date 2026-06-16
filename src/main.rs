use std::io;

fn main() {
    println!("Calculator coded in Rust");
    println!("Supports: + - * / ^ ");

    loop {
        print!("> ");
        use std::io::Write;
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "quit" || input == "exit" {
            empty_line();
            println!("Goodbye!");
            break;
        }

        if input.is_empty() {
            continue;
        }

        let result = evaluate_expression(input);
        println!("Result: {}\n", result);
    }
}

fn empty_line() {
    println!("");
}

fn evaluate_expression(expr: &str) -> f64 {
    let expr: String = expr.chars().filter(|c| !c.is_whitespace()).collect();

    if expr.is_empty() {
        println!("ERROR: Empty expression");
        return 0.0;
    }

    let mut last_op_pos = None;
    let mut last_op_char = None;

    for (i, c) in expr.chars().enumerate() {
        if c == '+' || c == '-' {
            last_op_pos = Some(i);
            last_op_char = Some(c);
            break;
        } else if c == '*' || c == '/' {
            if last_op_pos.is_none() {
                last_op_pos = Some(i);
                last_op_char = Some(c);
            }
        } else if c == '^' {
            if last_op_pos.is_none() {
                last_op_pos = Some(i);
                last_op_char = Some(c);
            }
        } else if c == '%' {
            if last_op_pos.is_none() {
                last_op_pos = Some(i);
                last_op_char = Some(c);
            }
        }
    }

    match last_op_pos {
        Some(pos) => {
            let left = &expr[0..pos];
            let right = &expr[pos + 1..];

            let left_val = evaluate_expression(left);
            let right_val = evaluate_expression(right);

            match last_op_char.unwrap() {
                '+' => left_val + right_val,
                '-' => left_val - right_val,
                '*' => left_val * right_val,
                '/' => {
                    if right_val != 0.0 {
                        left_val / right_val
                    } else {
                        println!("ERROR: Division by zero");
                        0.0
                    }
                }
                '^' => left_val.powf(right_val),
                '%' => {
                    if right_val != 0.0 {
                        left_val.rem_euclid(right_val)
                    } else {
                        println!("ERROR: Modulo by zero");
                        0.0
                    }
                }
                _ => 0.0,
            }
        }
        None => match expr.parse::<f64>() {
            Ok(num) => num,
            Err(_) => {
                println!("ERROR: Invalid number '{}'", expr);
                0.0
            }
        },
    }
}
