/*
    SHADOWING
    =========

    Shadowing cho phép một binding mới sử dụng lại tên của một binding đã tồn tại, trong cùng scope hoặc scope lồng nhau.
    (Binding: mối liên kết giữa một identifier (tên) với giá trị hoặc đối tượng mà identifier đó đại diện.)

    Các đặc điểm:
    - Tạo binding mới thay vì thay đổi binding hiện tại.
    - Binding trước đó không bị thay đổi, nhưng bị che khuất trong phạm vi mà binding mới có hiệu lực.
    - Khi scope lồng nhau kết thúc, binding bên ngoài có thể được truy cập trở lại.
    - Cho phép thay đổi kiểu dữ liệu giữa các lần khai báo.
    - Không yêu cầu `mut` vì mỗi lần shadowing đều tạo binding mới.

    Khác với phép gán lại giá trị (reassignment), shadowing là thao tác tạo binding mới.
*/

pub fn run() {
    let x = 100;
    println!("Initial x = {x}");

    {
        let x = 150;
        println!("Inner x = {x}");
    }

    println!("After inner scope, x = {x}");

    let x = 200;
    println!("After shadowing, x = {x}");
}
