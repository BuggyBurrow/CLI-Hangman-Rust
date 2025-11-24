use std::collections::HashSet;
use std::io;

fn main() {
    println!("Welcome to Buggy Hangman!");

    let mut game = Game::new("buggy".to_string());

    while game.state != GameState::GameOver {
        display_word(&game);
        game.add_guess(prompt_letter());

        println!("{:?}", game.guesses);

    }
}

fn display_word(game: &Game) {
    for letter in game.secret_word.chars() {
        if game.guesses.contains(&letter) {
            print!("{letter}");
        } else {
            print!("_ ");
        }
    }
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
}
