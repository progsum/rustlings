fn main() {
    // TODO: Create an array called `a` with at least 100 elements in it.
    // let a = ???

    let a = [42; 100]; // @progsum : array of 100 elements, each initialized to 42
println!("The array has {} elements.", a.len());
println!("The array has {} {} {} {}.", a[0],a[1],a[50],a[99]);
    if a.len() >= 100 {
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
        panic!("Array not big enough, more elements needed");
    }
}
