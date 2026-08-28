use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    let mut guess:String = String::new();

    let number_of_bytes:usize= io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line"); 
        //expect return the the value of Ok in the enumeration (state variable, define a state with value), called variants
        // or if we are
    
    println!("You guessed: {guess}\n");
    println!("Number Of Bytes of the guess {number_of_bytes}");
}
