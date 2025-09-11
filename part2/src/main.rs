// you'll need these two imports to read input form the user
use std::io;
use std::io::Write;
mod hangman_struct;
use hangman_struct::GameState;

fn main() {
    let mut hangman = GameState::new("test".to_string());
    
    println!("Welcome to Hangman!");
    println!("Word: {}", hangman.get_display_word());
    
    loop {
        // Check win condition
        if hangman.has_won() {
            println!("Congratulations! You won! The word was: {}", hangman.get_word());
            break;
        }
        
        // Check lose condition
        if hangman.is_game_over() {
            println!("You've lost! The word was: {}", hangman.get_word());
            break;
        }
        
        println!("Wrong guesses: {}/5", hangman.get_wrong_count());
        print!("Please guess a letter: ");
        
        // Make sure the prompt from the previous line gets displayed:
        io::stdout()
            .flush()
            .expect("Error flushing stdout.");

        let mut dirty_guess = String::new();
        io::stdin()
            .read_line(&mut dirty_guess)
            .expect("Error reading line.");
        let guess = dirty_guess.trim();

        if guess.len() != 1 {
            println!("Please enter exactly one letter.\n");
            continue;
        }

        let guess_char = guess.chars().next().unwrap();
        
        if !guess_char.is_alphabetic() {
            println!("Please enter a valid letter.\n");
            continue;
        }

        let guess_char = guess_char.to_ascii_lowercase();
        let correct = hangman.add_guess(guess_char);
        
        if correct {
            println!("Good guess!");
        } else {
            println!("Wrong letter!");
        }
        
        println!("Word: {}\n", hangman.get_display_word());
    }
    
}
