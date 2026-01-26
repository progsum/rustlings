#![allow(clippy::ptr_arg)]

// TODO: Fix the compiler errors without changing anything except adding or
// removing references (the character `&`).

// Shouldn't take ownership
fn get_char(data: &String) -> char {    //&String indicates no ownership taken! 
// call is also same format : get_char(&var)
    data.chars().last().unwrap()
}

// Should take ownership
fn string_uppercase(mut data: String) { //for mutating data, ownership is needed &data wont work!
    data = data.to_uppercase();
    println!("{data}");
}

fn takes_ownership_givesback(mut data: String) -> String {  // -> String is important!
    data = data.to_uppercase();
    println!("{data}");
    data    //can also return tuple etc.
}

   fn mutating_borrowed(s: &mut String) -> (&mut String, u32) {   //mutable reference
        s.push_str(", world");             
        (s, 1)   //returning tuple for fun!
}

fn main() {
    let data = "Rust is great!".to_string();

    //only borrow (&)
    let ret = get_char(&data);    //no onwership taken, "data" is still usable here
    println!("last char: {ret}");   //"ret" also is usable

    string_uppercase(data);
    // println!("{data}"); //since string_uppercase takes ownership, data is out of scope here
    //data is dropped when string_uppercase finishes

    //own mutate and give back (usual arg passing, fn has "mut")
    let data2 = "Rust is great!".to_string();
    let data2 = takes_ownership_givesback(data2);
    println!("{data2}"); //data2 is usable here since ownership was given back

    //borrow and mutate! (&mut)
    let mut s = String::from("hello");
    let ret = mutating_borrowed(&mut s);  //passing mutable reference
    //s is not accesible here if &mut wasnt used in println fn call.. but then 2nd mutation wouldnt be possible (line after)!
    //println!(" mutable reference : {}, {}, {}" , s, ret.0, ret.1); //mutable borrow later used in #47, "immutable borrow occurs in #49"
    //println!(" mutable reference : {}, {}, {}" , &mut s, ret.0, ret.1); //"second mutable borrow occurs here"
    //but this allowed, check more...
    println!("s after mutation: {}", s);
    //also, this is allowed: new scope!! can be mutable again
    {
        let s_mut_ref = &mut s;  //new mutable reference
        s_mut_ref.push_str("!!!");
        println!("s_mut_ref after 2nd mutation of s: {}", s_mut_ref);
    } 
    println!("s after mutation: {}", s);

    //https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html

    //Borrowing is preferable to ownership transfer because:
    //avoids unnecessary cloning and copying of data, leading to better performance and
    //memory efficiency, especially for large data structures.

    

//| Syntax | Description | Function Signature Example | Notes |
//|--------|-------------|----------------------------| -----|  
//| `&T`   | Immutable borrow | `fn borrows_immutably(data: &T)` |  can return new object, but cant mutate T |
//| `T`    | Ownership transfer | `fn takes_ownership(mut data: T)` |   generally mutates or consumes T |
//| `&mut T` | Mutable borrow | `fn borrows_mutably(data: &mut T)` |    mutates T without taking ownership, effecient |

//At any given time, you can have either one mutable reference or any number of immutable references.
//References must always be valid. (ie cant return reference to a fn-scoped object from a function to a calling method)
//ie Rust's ownership system ensures that references do not outlive the data they point to, preventing dangling references.

//by these rules, Rust prevents data-race at compile time! Hence safe concurrency!

//println does not have a &str1 in fn call, yet variables are available/mutable after use!
// Automatic Borrowing: The macro automatically borrows arguments by reference(compile time code gen?), preventing unintended ownership transfers. 

// sequence of ownership transfer and borrowing matters!
let mut s = String::from("hello");

    let r1 = &s; // no problem
    let r2 = &s; // no problem
    //let r3 = &mut s; // not allowed, since r1 and r2 are being borrowed and in scope. They should not be caught by surprise!
    println!("{r1} and {r2}");
    // Variables r1 and r2 will not be used after this point.

    let r3 = &mut s; // no problem, r1, r2 are out of scope
    println!("{r3}");

}