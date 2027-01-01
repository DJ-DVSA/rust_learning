fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

// Cannot compile as there are types which can't use >
fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

use generics_traits::{Speak, Dog, Cat, Rabbit}; // because I used lib.rs, the name of the module is the name of the crate, generics_traits

fn main() {


    let dog1 = Dog {
        type_name: String::from("Dog"),
        sound: String::from("Woof"),
    };
    println!("{}", dog1.speak());

    let rabbit1 = Rabbit {
        type_name: String::from("Rabbit"),
    };
    println!("{}", rabbit1.speak());

    let cat1: Cat = Cat {
        type_name: String::from("Cat"),
        sound: String::from("Meow"),
    };
    println!("{}", cat1.speak());   

    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("The largest number is {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {result}");

    let int_struct = Point { x: 5, y: 10 };
    println!("The int_struct is: x = {}, y = {}", int_struct.x, int_struct.y);

    let float_struct = Point { x: 1.02, y: 4.02 };
    println!("The float_struct is: x = {}, y = {}", float_struct.x, float_struct.y);

    let mixed_struct = Point2 { x: 'a', y: 4 };
    println!("The mixed_struct is: x = {}, y = {}", mixed_struct.x, mixed_struct.y);

    let mixed_struct2 = Point2 { x: 'b', y: 3.14 };
    let mixed_struct3 = mixed_struct.mixup(mixed_struct2);
    println!("The mixed_struct3 is: x = {}, y = {}", mixed_struct3.x, mixed_struct3.y);

}

// Struct defined with generics
struct Point<T> { // because only one type defined x and y must use the same type
    x: T,
    y: T,
}

// Struct defined with multiple generic types
struct Point2<T, U> {
    x: T,
    y: U,
}

// Point2 implementation (stupid example to mix up 2 Point2 structs)
// Note, the generics of the mixup function are independent of the generics of the Point2 struct
impl<T, U> Point2<T, U> {
    fn mixup<V, W>(self, other: Point2<V, W>) -> Point2<T, W> { // Have <V, W> after the function definition due to the the second Point2 arg
        Point2 {
            x: self.x,
            y: other.y,
        }
    }
}
