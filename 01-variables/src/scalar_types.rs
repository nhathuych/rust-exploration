pub fn run() {
    integer_examples();
    float_examples();
    boolean_examples();
    character_examples();
}

fn integer_examples() {
    let a = 123_456; // Decimal
    let b = 0xff; // Hexadecimal
    let c = 0o77; // Octal
    let d = 0b11_110_001_001_000_000; // Binary
    let e = b'A'; // Byte (u8)

    println!("Integer: {a}, {b}, {c}, {d}, {e}");
}

fn float_examples() {
    let x: f64 = 9.1;
    let y: f64 = 2.3;

    let sum = x + y;
    let difference = x - y;
    let product = x * y;
    let quotient = x / y;

    println!(
        "Float: Addition = {sum}, Subtraction = {difference}, Multiplication = {product}, Division = {quotient}"
    );
}

fn boolean_examples() {
    let is_fun: bool = true;
    let is_hard: bool = false;
    let greater = 2 > 1;
    let equal = 3.3 == 3.3;
    let not_equal = 4.1 != 4.1;

    println!(
        "Boolean: {is_fun}, {is_hard}, Greater = {greater}, Equal = {equal}, Not Equal = {not_equal}"
    );
}

fn character_examples() {
    let char: char = 'Á'; // A single Vietnamese character
    let icon: char = '🦀'; // A single Unicode emoji

    println!("Character: {char}, {icon}");
}
