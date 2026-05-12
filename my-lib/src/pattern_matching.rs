///

use std::fmt;

#[derive(Debug)]
pub enum Data {
    Number(i32),
    Text(String),
    Composite(Vec<Data>),
}

/// implement Display for pretty-printing Data
impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Data::Number(n) => write!(f, "Number({})", n),
            Data::Text(s) => write!(f, "Text(\"{}\")", s),
            Data::Composite(vec) => {
                let parts: Vec<String> = vec.iter().map(|d| format!("{}", d)).collect();
                write!(f, "Composite([{}])", parts.join(", "))
            }
        }
    }
}

/// the function 'mu' represents the abstract mapping: D -> E
/// Here, we map input data to a vector of strings representing the decomposition (Ensemble E).
fn mu(data: Data) -> Option<Vec<String>> {
    match data {
        Data::Number(x) if x >= 0 => Some(vec![format!("Positive numer: {}", x)]),
        Data::Number(x) => Some(vec![format!("Non-positive numer: {}", x)]),
        Data::Text(ref s) if s.len() > 5 => Some(vec![format!("Long text: \"{}\"", s)]),
        Data::Text(s) => Some(vec![format!("Short text: \"{}\"", s)]),
        Data::Composite(vec) => {
            let mut results = Vec::new();
            for d in vec {
                if let Some(mut res) = mu(d) {
                    results.append(&mut res);
                }
            }
            Some(results)
        }
    }
}

fn extract_number(data: Data) -> Option<i32> {
    match data {
        Data::Number(x) => Some(x),
        _ => None,
    }
}

fn square_number(x: i32) -> i32 {
    x * x
}

fn composed_function(data: Data) -> Option<i32> {
    extract_number(data).map(|num| square_number(num))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mu() {
        let number_positive = Data::Number(42);
        let number_negative = Data::Number(-7);
        let short_text = Data::Text(String::from("Rust"));
        let long_text = Data::Text(String::from("Programming Language"));
        let composite_data = Data::Composite(vec![number_positive, short_text, 
                                                  Data::Composite(vec![number_negative, long_text]),
            ]);
        
        if let Some(decomposition) = mu(composite_data) {
            println!("Decomposition Result: ");
            for line in decomposition {
                println!("  {}", line);
            }
        }
        
        let data_for_composition = Data::Number(8);
        if let Some(result) = composed_function(data_for_composition) {
            println!("result of composed function (square of number): {}", result);
        } else {
            println!("No valid pattern matched for composition");
        }
    }
}