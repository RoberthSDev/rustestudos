use std::io;

fn main() {
    const MEDIA_MINIMA: f32 = 6.0;

    println!("{MEDIA_MINIMA:?}");

    println!("Digite a primeira letra do seu nome: ");
    let mut inicial = String::new();

    io::stdin()
            .read_line(&mut inicial)
            .expect("falha ao ler inicial");

    let inicial: String = inicial.trim().parse().expect("letra inicial não é uma string");

    println!("Digite sua idade: ");
    let mut idade = String::new();

    io::stdin()
            .read_line(&mut idade)
            .expect("falha ao ler idade");

    let idade: i16 = idade.trim().parse().expect("idade não é um número");

    println!("Digite seu periodo da faculdade: ");
    let mut periodo = String::new();

    io::stdin()
            .read_line(&mut periodo)
            .expect("falha ao ler periodo");

    let periodo: i16 = periodo.trim().parse().expect("periodo não é um número");

    let aluno = (inicial.clone(), idade, periodo);

    println!("{aluno:?}");


    println!("Digite suas notas: ");

    println!("nota 1:");
    let mut nota1 = String::new();

    io::stdin()
        .read_line(&mut nota1)
        .expect("falha ao ler a linha");    
    
    let nota1: f32 = nota1.trim().parse().expect("nota1 não é um número");

    println!("nota 2:");
    let mut nota2 = String::new();

    io::stdin()
        .read_line(&mut nota2)
        .expect("falha ao ler a linha");

    let nota2: f32 = nota2.trim().parse().expect("nota2 não é um número");

    println!("nota 3:");
    let mut nota3 = String::new();

    io::stdin()
        .read_line(&mut nota3)
        .expect("falha ao ler a linha");
    
    let nota3: f32 = nota3.trim().parse().expect("nota3 não é um número");

    println!("nota 4:");
    let mut nota4 = String::new();

    io::stdin()
        .read_line(&mut nota4)
        .expect("falha ao ler a linha");
    
    let nota4: f32 = nota4.trim().parse().expect("nota4 não é um número");

    let a = [nota1, nota2, nota3, nota4];

    println!("Aluno: {inicial} | Idade: {idade} | Periodo: {periodo} |");

    let media = ( a[0] + a[1] + a[2] + a[3] ) / 4.0;

    println!("Media: {media}");

    let mut faltas = 3.0;

    faltas = faltas + 2.0;

    let carga = "60";

    let carga: f32 = carga.trim().parse().expect("não é um número");

    println!("Faltas: {faltas} de {carga}");
    
    let frequencia = 100.0 - (faltas / carga) * 100.0;

    println!("Frequência: {frequencia:.1}");

    let aprovado: bool = frequencia >= 75.0 && media >= MEDIA_MINIMA;

    println!("Aprovado: {aprovado}");
}
