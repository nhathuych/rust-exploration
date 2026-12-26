#[derive(Debug)]
struct Member {
    username: String,
    email: String,
    age: i64,
    active: bool,
}

fn new_member(username: String, email: String, age: i64) -> Member {
    Member {
        username,
        email,
        age,
        active: true,
    }
}

impl Member {
    fn say_hello(&self) -> String {
        format!("Hello, {}!", self.username)
    }

    fn compare_age(&self, another: &Member) -> String {
        if self.age > another.age {
            format!("{} is older than {}.", self.username, another.username)
        } else if self.age < another.age {
            format!("{} is younger than {}.", self.username, another.username)
        } else {
            format!("{} & {} are the same age.", self.username, another.username)
        }
    }
}

fn main() {
    let mut member1: Member = new_member(String::from("Huy"), String::from("huy1@gmail.com"), 19);
    member1.username = String::from("Huy Dev");
    println!("{}", member1.say_hello());
    println!("{:#?}", member1);

    let member2 = Member {
        username: String::from("Joe"),
        email: String::from("huy2@gmail.com"),
        ..member1
    };
    println!("\n{}", member2.compare_age(&member1));
    println!("{:#?}", member2);
}
