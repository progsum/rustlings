# Move Semantics

These exercises are adapted from [pnkfelix](https://github.com/pnkfelix)'s [Rust Tutorial](https://pnkfelix.github.io/rust-examples-icfp2014/) -- Thank you Felix!!!

## Further information

For this section, the book links are especially important.

- [Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [Reference and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

progsum :
 heap : pointers, but compiler would know what size to reserve 
 stack : for functions params etc, LIFO
 
 extracts : Keeping track of what parts of code are using what data on the heap, minimizing the amount of duplicate data on the heap, and cleaning up unused data on the heap so that you don’t run out of space are all problems that ownership addresses. Once you understand ownership, you won’t need to think about the stack and the heap very often. But knowing that the main purpose of ownership is to manage heap data can help explain why it works the way it does.

1. Each value in Rust has an owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped.

Vectors:
vectors are stored in heap, arrays are fixed length.

Strings:
how does complier detertmine size for strings? For literals, yes known at compile time...but others? Memory must be requested from memory allocator at runtime!!
Rust would drop the memory as soon as scope is exited, say fn attribute within a fn body is dropped at end of the fn call.

    let s1 = String::from("hello");
    let s2 = s1;    //heap will have 1 copy, stack would have only s2
    println!("{s1}, world!"); //compile error.
also, since makes the variable redundant, its called "move"

    let mut s = String::from("hello");
    s = String::from("ahoy");   //heap would have 2 entries, stack would point to "ahoy". Rust would remove "hello" from heap immediately
    println!("{s}, world!");

    clone : would copy the data into heap, and stack would have pointers to respective objs

    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}"); //works!! primitive datatypes(u32, f64, char, bool) have fixed sizes, and can be copied in stack easily. Note : tuples with primitive types also are copied auto in stack.

    see move_semantics5.rs for function arg rules.

