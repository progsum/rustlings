// TODO: Fix the compiler error without changing the function signature.
fn current_favorite_color() -> String {
    "blue".to_string()
}

fn main() {
    let answer = current_favorite_color();
    println!("My current favorite color is {answer}");

    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2);
    println!("s2 is {s2}"); //not owned by push_str()
    println!("s1 is {s1}");

    let s3 = '!';   //for characters, use push()
    s1.push(s3);
    println!("s3 is {s3}"); //not owned 
    println!("s1 is {s1}");
    
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + "-" + &s2; // note s1 has been moved here and can no longer be used
    // fn add(self, s: &str) -> String { //s2 is to be borrowed, so " + &s2 "
    let s4 = format!("{s3}-{s2}");  //easier syntax, no borrowing syntax!
    println!("{s3}");
    println!("{s4}");

    let s5 = String::from("नमस्ते");
    let c1 = &s5.chars().nth(0); //A String is a wrapper over a Vec<u8>
    //println!("{}",c1.unwrap()); //cannot be indexed directly. unwrap() needed

    let s6 = String::from("abनमस्तेЗдab");
    for i in 0..s6.len() {
        print!("{} : ", s6.bytes().nth(i).unwrap());
        if(s6.chars().nth(i)!=None){
            println!("{}", s6.chars().nth(i).unwrap());
        }
        //why error?
        //called `Option::unwrap()` on a `None` value
        
    }
    
}
