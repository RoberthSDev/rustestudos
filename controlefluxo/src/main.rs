use std::io;

fn main() {
    let entrada = String::new();

    while entrada != "0" {
        println!("Digite um número, 0 para parar:");

        let mut entrada = String::new();

        io::stdin()
            .read_line(&mut entrada)
            .expect("Erro ao ler entrada");

        entrada
            .trim()
            .parse::<i32>()
            .expect("Digite um número válido");

        println!("Você digitou: {}", entrada);
    }
}