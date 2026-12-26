/// Soma dois números inteiros e retorna o resultado.
fn somar(a: i32, b: i32) -> i32 {
    a + b
}

/// Recebe uma tupla de dois inteiros e retorna a soma.
fn soma_tupla((a, b): (i32, i32)) -> i32 {
    a + b
}

fn main() {
    let x = soma_tupla;

    let resp = x((5, 2));

    println!("{}", resp);

    println!("{}", somar(9,2));
}
