fn main() {
    println!("Hello, world!");

    // Rust package: a Cargo project containing one or more crates.
    // A crate: a binary or library that is compiled into a unit.
    // A module: a way to organize code and control its visibility within a crate.

    let x = 10;
    let y: i32 = 2;

    let sum = add(x, y);
    println!("The sum of {} and {} is {}", x, y, sum);

    println!("x = {x}");
}

fn add(mut a:  i32, b: i32) -> i32 {
    a = a *2;
    a + b
}

