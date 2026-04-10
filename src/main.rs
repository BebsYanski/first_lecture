use std::io;
fn main() {
    let mut age = String::new();

    println!("What is your age?");

    io::stdin()
        .read_line(&mut age)
        .expect("Failed to read line");

    let age: u32 = age.trim().parse().expect("Enter a valid number");

    println!("Your age is {}", age as f64 + 10.1);
}
