// Ownership: Quyền sở hữu dữ liệu.
// Mỗi giá trị có một owner tại một thời điểm.
// Khi owner ra khỏi scope, giá trị sẽ được drop.

pub fn run() {
    let s1 = String::from("Hello");
    let s2 = s1; // Ownership được chuyển từ name1 sang name2

    // println!("{s1}"); // s1 không còn hợp lệ
    println!("{s2}");
}
