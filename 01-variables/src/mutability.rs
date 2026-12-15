#[allow(unused_assignments)] // Tắt warning khi biến được gán giá trị nhưng giá trị đó chưa được sử dụng.

pub fn run() {
    let x = 10; // immutable: không thể thay đổi giá trị sau khi khởi tạo.

    let mut y = 20; // mut = mutable: cho phép thay đổi giá trị của biến.
    y = 30;

    println!("x = {x}");
    println!("y = {y}");
}
