// References: Tham chiếu đến dữ liệu mà không sở hữu dữ liệu.
// &T: Immutable reference (chỉ đọc).
// &mut T: Mutable reference (đọc và thay đổi).
// *ref: Dereference để truy cập giá trị thông qua reference.

pub fn run() {
    let mut number = 10;

    // Immutable reference
    let ref1 = &number;

    println!("ref1 = {}", ref1);

    // Mutable reference
    let ref2 = &mut number;

    *ref2 += 20;

    println!("number = {}", number);
}
