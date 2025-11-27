use std::collections::HashSet;
use std::io;

// TODO
// display hangman
// win / lose conditions
// play again option


fn main() {
    print!("{}[2J", 27 as char);
    
    let mut game = Game::new("buggy".to_string());
    
    display_hangman(&game);
    println!("Welcome to Buggy Hangman!\n");

    while game.state != GameState::GameOver {
        
        display_word(&game);
        game.add_guess(prompt_letter());
        
        print!("{}[2J", 27 as char);
        display_hangman(&game);
        display_incorrect_guesses(&game);

    }
}

fn display_word(game: &Game) {
    for letter in game.secret_word.chars() {
        if game.guesses.contains(&letter) {
            print!("{letter} ");
        } else {
            print!("_ ");
        }
    }
    println!("");
}

fn display_incorrect_guesses(game: &Game) {
    print!("Incorrect letters: ");
    for char in game.get_incorrect_guesses() {
        print!("{char} ");
    }
    println!("");
    println!("");
}

fn display_hangman(game: &Game) {
    let incorrect_count = game.get_incorrect_guesses().len();
    let head = ['😁', '🙂', '😥', '😧', '😨', '💀', '🪦'];
    
    println!("     {}", head[incorrect_count]);

    println!("    body");
    println!("    body");
    println!("");

}

fn prompt_letter() -> char {
    let mut user_input = String::new();

    loop {
        println!("Guess a letter: ");
        user_input.clear();

        io::stdin()
            .read_line(&mut user_input)
            .expect("Error reading input");


        if user_input.is_empty() {
            continue;
        }

        let letter = user_input.trim().chars().next().unwrap();
        if letter.is_alphabetic() {
            return letter.to_ascii_lowercase()
        }
    }
}

fn get_char_set(word: &str) -> HashSet<char> {
    let mut char_set = HashSet::new();
    for char in word.chars() {
        char_set.insert(char);
    }
    char_set
}


#[derive(Debug, PartialEq, Eq)]
enum GameState {
    Play,
    Win,
    Lose,
    GameOver,
}

#[derive(Debug)]
struct Game {
    secret_word: String,
    guesses: HashSet<char>,
    attempts: u8,
    max_attempts: u8,
    wins: u8,
    losses: u8,
    state: GameState,
}

impl Game {
    fn new(secret_word: String) -> Self {
        Self {
            secret_word,
            guesses: HashSet::new(),
            attempts: 0,
            max_attempts: 6,
            wins: 0,
            losses: 0,
            state: GameState::Play,
        }
    }
    
    fn add_guess(&mut self, letter: char) {
        self.guesses.insert(letter);
    }

    fn get_incorrect_guesses(&self) -> HashSet<char> {
        &self.guesses - &get_char_set(&self.secret_word)
    }
}
