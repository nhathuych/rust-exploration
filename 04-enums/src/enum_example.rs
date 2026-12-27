enum Day {
    Monday,
    Tuesday,
    Wednesday,
}

pub fn run() {
    let today = Day::Monday;

    match today {
        Day::Monday => println!("Today is Monday"),
        Day::Tuesday => println!("Today is Tuesday"),
        Day::Wednesday => println!("Today is Wednesday"),
    }
}
