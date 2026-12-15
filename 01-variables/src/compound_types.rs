pub fn run() {
    tuple_examples();
    array_examples();
}

fn tuple_examples() {
    println!("\n--- TUPLE ---");

    let tup: (&str, i32) = ("hello", 100_000);
    let (s, i): (&str, i32) = tup;

    println!("Tuple{:?}: {}, {}", tup, tup.0, tup.1);
    println!("Destructured tuple: {}, {}", s, i);
}

// Rust array tương tự Go array: kích thước cố định (fixed-size), và kích thước là một phần của type.
// Không thể thêm/xóa phần tử (push/pop), chỉ có thể sửa giá trị nếu khai báo biến với `mut`.
fn array_examples() {
    println!("\n--- ARRAY ---");

    // let numbers: [i32; 3] = [100, 200, 300]; // immutable
    // numbers[0] = 999; // Compile error
    let mut numbers: [i32; 3] = [100, 200, 300]; // mutable
    numbers[0] = 99;
    println!(
        "Array: First = {}, Second = {}, Third = {}",
        numbers[0], numbers[1], numbers[2]
    );

    let [a, b, c] = numbers;
    println!("Array Destructured: {}, {}, {}", a, b, c);

    let hash_values: [i32; 32] = [0; 32];
    println!("Hash length: {}", hash_values.len());
    println!("First element: {:?}", hash_values.first().unwrap());
    println!("Last element: {:?}", hash_values.last().unwrap());
    println!("Sum of hash values: {}", hash_values.iter().sum::<i32>());
    println!("Is hash empty: {}", hash_values.is_empty());
    for (i, val) in hash_values.iter().enumerate() {
        print!("{val}");
        if i < hash_values.len() - 1 {
            print!(", ");
        } else {
            println!();
        }
    }
}
