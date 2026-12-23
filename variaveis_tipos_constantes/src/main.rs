#![allow(unused)]
fn main() {
    const TRES: u32 = 60 * 60 * 3;

    println!("{}", TRES);

    let x = 5; 

    let x = x + 1;

    {
        let x = x * 2;
        println!("o valor de x no escopo local é {x}");
    }
    

    println!("o valor de x é {x}");

    let espacos = "    ";
    let espacos = espacos.len();

    println!("{}", espacos);

    
}
