enum Coin {
    SOL,
    ADA,
    LINK,
    DOGE,
}

fn coin_name(coin: Coin) {
    match coin {
        Coin::SOL => println!("Solana"),
        Coin::ADA => println!("Cardano"),
        Coin::LINK => println!("Chainlink"),
        Coin::DOGE => println!("Dogecoin"),
    }
}

pub fn run() {
    coin_name(Coin::SOL);
    coin_name(Coin::ADA);
    coin_name(Coin::LINK);
    coin_name(Coin::DOGE);
}
