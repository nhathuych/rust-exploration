mod compound_types;
mod constants;
mod mutability;
mod scalar_types;
mod shadowing;

fn main() {
    println!("\n>>> 1. MUTABILITY");
    mutability::run();

    println!("\n>>> 2. CONSTANTS");
    constants::run();

    println!("\n>>> 3. SHADOWING");
    shadowing::run();

    println!("\n>>> 4. DATA TYPES");

    println!("\n>>> 4.1. SCALAR TYPES");
    scalar_types::run();

    println!("\n>>> 4.2. COMPOUND TYPES");
    compound_types::run();
}
