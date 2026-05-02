// unit converter
/*1. Volume
2. mass
3. length 
4. temperature */

use std::io::{self, Write};
use std::str::FromStr;

// ==========================================
// MODULE 1: UNITS
// Handles the definition and parsing of units
// ==========================================
pub mod units {
    use std::str::FromStr;

    // enum to strictly define what units exist
    #[derive(Debug, Clone, Copy)]
    pub enum Unit {
        // Volume 
        Gallon,
        Liter,
        // mass
        Ounce,
        Pound,
        Kilogram,
    }

    // implement FromStr teaches Rust how to convert a &str into a `Unit`
    impl FromStr for Unit {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            match s.to_lowercase().as_str() {
                "gal" | "gallon" | "gallons" => Ok(Unit::Gallon),
                "l" | "liter" | "liters" => Ok(Unit::Liter),
                "lb" | "pound" | "pounds" => Ok(Unit::Pound),
                "oz" | "ounce" | "ounces" => Ok(Unit::Ounce),
                "kg" | "kilogram" | "kilograms" => Ok(Unit::Kilogram),
                _ => Err(format!("'{}' is not a supported unit.", s)),
            }
        }
    }
}

// ==========================================
// MODULE 2: CONVERTER
// Handles the math and business logic
// ==========================================
pub mod converter {
    use super::units::Unit;

    #[derive(Debug)]
    pub struct Measurement {
        pub value: f64,
        pub unit: Unit,
    }

    impl Measurement {
        // standardize everything to base unit 
        pub fn to_standard(&self) -> Measurement {
            match self.unit {
                // volume base: liter
                Unit::Gallon => Measurement { value: self.value * 3.78541, unit: Unit::Liter },
                Unit::Liter => Measurement { value: self.value, unit: Unit::Liter },
                // mass base: kg
                Unit::Ounce => Measurement { value: self.value * 0.02835, unit: Unit::Kilogram },
                Unit::Pound => Measurement { value: self.value * 0.4536, unit: Unit::Kilogram },
                Unit::Kilogram => Measurement { value: self.value, unit: Unit::Kilogram },
            }
        }
    }
}

use converter::Measurement;
use units::Unit;

fn main() {
    println!("===Unit converter===");
    println!("Supported: gal, l, kg, oz, lb");

    loop {
        print!("\nEnter value and unit (or 'q' to quit): ");
        io::stdout().flush().unwrap();   // ensure the prompt print before input

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading your input");
            continue;
        }

        let input = input.trim();

        if input.trim().is_empty() {
            continue;
        }

        if input.eq_ignore_ascii_case("q") {
            println!("bye!");
            break;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.len() != 2 {
            println!("Invalid format. Please use '<value>' '<unit>'");
            continue;
        }

        // parse the value and unit
        let value = match parts[0].parse::<f64>() {
            Ok(num) => num,
            Err(_) => {
                println!("Error: '{}' is not a valid number", parts[0]);
                continue;
            }
        };

        let unit = match Unit::from_str(parts[1]) {
            Ok(u) => u,
            Err(e) => {
                println!("Error: {}", e);
                continue;
            }
        };

        let measurement = Measurement { value, unit };
        let standardized = measurement.to_standard();

        println!(
            "{:.2} {:?} -> {:.4} {:?}",
            measurement.value, measurement.unit, standardized.value, standardized.unit
        );
    }
}
