mod borrowing;
mod ownership;
mod references;

fn main() {
    println!("\n>>> 1. OWNERSHIP");
    ownership::run();

    println!("\n>>> 2. BORROWING");
    borrowing::run();

    println!("\n>>> 3. REFERENCES");
    references::run();
}
