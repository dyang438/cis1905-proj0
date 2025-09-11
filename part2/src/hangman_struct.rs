use std::collections::HashSet;

pub struct GameState {
    word: String,
    guessed_letters: HashSet<char>,
    wrong_letters: HashSet<char>,
}

impl GameState {
    pub fn new (starting_word: String) -> GameState {
        GameState {
            word : starting_word, 
            guessed_letters: HashSet::new(),
            wrong_letters : HashSet::new(),
        }
    }

    pub fn add_guess(&mut self, guess: char) -> bool {
        if self.guessed_letters.insert(guess) {
            if self.word.contains(guess) {
                true // correct guess
            } else {
                self.wrong_letters.insert(guess);
                false // wrong guess
            }
        } else {
            println!("You already guessed that letter!");
            true // already guessed, don't count as wrong
        }
    }

    pub fn get_display_word(&self) -> String {
        self.word.chars()
            .map(|c| {
                if self.guessed_letters.contains(&c) {
                    c.to_string()
                } else {
                    "_".to_string()
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }

    pub fn has_won(&self) -> bool {
        self.word.chars().all(|c| self.guessed_letters.contains(&c))
    }
    
    pub fn get_word(&self) -> &str {
        &self.word
    }
    
    pub fn get_wrong_count(&self) -> i32 {
        return self.wrong_letters.len() as i32;
    }
    
    pub fn is_game_over(&self) -> bool {
        self.get_wrong_count() >= 5 
    }
}
