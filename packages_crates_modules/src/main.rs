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

    {
        let q: i32 = 2;
        let p: i32 = q; // for variables on the stack, copying is cheap and ownership is not moved

        println!("p = {p}, q = {q}");
        
        println!("p = {p}, address = {:p}", &p);
        println!("q = {q}, address = {:p}", &q);

        let s = String::from("Hello");
        println!("s = {s}");
        //println!("s = {s}, address = {:p}", &s); // :p tells println to format as a memory address
        println!("s text address:  {:p}", s.as_ptr());


        let s2 = s; // this moves the ownership of the string from `s` to `s2`
        println!("s2 = {s2}"); // for variables on the heap, ownership is moved rather than copied
        //println!("s = {s}"); // this would cause an error because `s` has been moved to `s2`

        //println!("s2 = {s2}, address = {:p}", &s2); // show the address of s2 as well
        println!("s2 text address: {:p}", s2.as_ptr());

        let s3: String = s2.clone(); // clone creates a deep copy of the string
        println!("s3 = {s3}");
        println!("s3 text address: {:p}", s3.as_ptr());
    }

    //println!("s = {s}"); this would cause an error because `s` is not in scope here.
    // Function moving ownership example
  {  let s = String::from("Hello");
   println!("s text address: {:p}", s.as_ptr());


    let s2 = move_ownership(s);
    //println!("s text address: {:p}", s.as_ptr()); // s is out of scope after being moved to s2
    println!("s2 text address: {:p}", s2.as_ptr());
    println!("s2 after move_ownership = {s2}");
}
}

fn move_ownership(x: String) -> String {
    println!("x text address in function: {:p}", x.as_ptr());
    x
}

fn add(mut a:  i32, b: i32) -> i32 {
    a = a *2;
    a + b
    
}

