mod enum_example;
mod match_example;
mod option_example;

fn main() {
    println!("\n>>> 1. Enum:");
    enum_example::run();

    println!("\n>>> 2. Option:");
    option_example::run();

    println!("\n>>> 3. Match:");
    match_example::run();
}
