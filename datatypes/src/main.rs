fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    println!("{tup:?}");

    let (x, _y, _z) = tup;

    println!("{x}");

    println!("{} {}", tup.2, tup.1);

    let a: [i32; 5] = [1, 2, 3, 4 ,5];

    println!("{a:?}");

    let b = [3; 5];

    println!("{b:?}");

    
}
