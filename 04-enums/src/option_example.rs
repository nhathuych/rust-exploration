pub fn run() {
    let username: Option<&str> = Some("John");
    let address: Option<&str> = None;
    let age: Option<i32> = Some(21);

    match username {
        Some(name) => println!("Username: {}", name),
        None => println!("No username found"),
    }

    match address {
        Some(addr) => println!("Address: {}", addr),
        None => println!("No address found"),
    }

    match age {
        Some(num) => println!("Age: {}", num),
        None => println!("Age is not provided"),
    }

    println!("Lunar age: {}", 1 + age.unwrap_or(0));
}
