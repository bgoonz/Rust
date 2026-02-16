pub fn run() {
    let mut s = String::from("hello");

    s.push_str(", world!"); // push_str() appends a literal to a String

    println!("{s}"); // this will print `hello, world!`
    // The double colon `::` operator namespaces `from` under `String`.
    let s1 = String::from("hello");
    let s2 = s1;
    //println!("{s1}"); // this will cause an error because s1 has been moved to s2
    //The reason for this is because a string is stored as a pointer to a heap-allocated buffer, along with its length and capacity. When we assign s1 to s2, Rust does not create a copy of the string data; instead, it moves the ownership of the data from s1 to s2. After this move, s1 is no longer valid and cannot be used, which is why trying to print s1 would cause an error.
    println!("{s2}"); // this will cause an error because s1 has been moved to s2
    // Assigning s2 = s1 is similar to a shallow copy but it is defferent because it invalidates the first variable.
    //In rust this is know as a move.
    // This means we only need to free memory once when s2 goes out of scope.

    //When you assign a completly new value to an existing variable rust will drop and free the original value imediatly.
    let mut drop_string = String::from("hello");
    println!("{drop_string}, world!");
    drop_string = String::from("ahoy");
    //after the line abovve "hello" is dropped.
    println!("{drop_string}, world!");

    //If we do wish to deeply copy the heap data of string we can use the colone method.
    let s3 = String::from("hello");
    let s4 = s3.clone();
    println!("s3 = {s3}, s4 = {s4}");

    takes_ownership(s); // s's value moves into the function...
    // ... and so is no longer valid here

    let x = 5; // x comes into scope

    makes_copy(x); // Because i32 implements the Copy trait,
    // x does NOT move into the function,
    // so it's okay to use x afterward.
}
fn takes_ownership(some_string: String) {
    // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
// memory is freed.

fn makes_copy(some_integer: i32) {
    // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.
