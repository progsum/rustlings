# Structs

Rust has three struct types: a classic C struct, a tuple struct, and a unit struct.

## Further information

- [Structures](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)
- [Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)

Structs are good for naming (vs tuples, which are positional)

#[derive(Debug)]    //for pretty-print (see at the end)
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {    //method 
    fn areaMethod(&self) -> u32 {   //&self is shorthand for "self: &Self" .. borrowed and not mutated! (similar to fn area())
        self.width * self.height
    }
    fn can_hold(&self, other: &Rectangle) -> bool { //multiple rects as args
        self.width > other.width && self.height > other.height
    }
    fn square(size: u32) -> Self {  //associated methods (or factory methods??)
        Self {
            width: size,
            height: size,
    } //let sq = Rectangle::square(3);
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: 30,
        height: dbg!(25 * scale), //dbg log along with assignment!
    };
    println!("rect1 is {rect1:?}"); //rect1 is Rectangle { width: 30, height: 50 }
    println!("rect1 is {rect1:#?}"); // multiline, each line has 1 kv
    dbg!(&rect1);   //stderr
    println!("The area of the rectangle is {} square pixels.", area(&rect1) );  //fn .. area(&rect1)
    println!("The area of the rectangle is {} square pixels.",rect1.area());    //method ... rect1.area()
}

//structs borrowing is prefered (rectangle: &Rectangle), so that no expensive copying if either mutated or owned by the function!
fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

//methods are functions, but scoped within a struct for eg. rect1.area() vs area(&rect1)



