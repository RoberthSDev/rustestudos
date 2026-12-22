use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("adivinhe o número!");

    let numero_secreto = rand::rng().random_range(1..=100);

    let mut cont: u16 = 0;
    
    loop {
        println!("insira o seu chute: ");

        let mut chute = String::new();

        io::stdin()
            .read_line(&mut chute)
            .expect("Falha ao ler a linha");

        let chute: u8 = match chute.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("seu chute: {chute}");

        cont += 1;

        match chute.cmp(&numero_secreto) {
            Ordering::Less => println!("Muito pequeno!"),
            Ordering::Greater => println!("Muito grande!"),
            Ordering::Equal => {
                println!("você venceu!");
                println!("com {cont} chutes");
                break;
            },
        }
    }
}
