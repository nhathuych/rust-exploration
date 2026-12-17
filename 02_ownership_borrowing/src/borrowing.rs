// Borrowing: Mượn dữ liệu thông qua references mà không lấy ownership.
// Immutable borrow (&T): Chỉ đọc dữ liệu.
// Mutable borrow (&mut T): Có thể đọc và thay đổi dữ liệu.

pub fn run() {
    let s1 = String::from("Hello");

    // Immutable Borrowing
    let len = calculate_length(&s1);
    println!("The length of '{s1}' is {len}");

    // Mutable Borrowing
    let mut s2 = String::from("Hello");
    change_string(&mut s2);
    println!("{s2}");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change_string(s: &mut String) {
    s.push_str(", World!");
}
