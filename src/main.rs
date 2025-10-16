
use std::collections::HashMap;
use std::io;
use rand::seq::IteratorRandom;

fn main() {
    println!("Welcome to RockPaper!");
    let R = "R";
    let P = "P";
    let S = "S";
    
    let rules = HashMap::from([
    (R, S),
    (S, P),
    (P, R),
]);
    
   

    let msg = HashMap::from([
        (0, "It's a tie!"),
        (1, "I win!"),
        (-1, "You cheated!")
    ]);

    loop {
        let mut random = rand::thread_rng();
        let ai = rules.keys().choose(&mut random).unwrap();
        let mut guess = String::new();

        io::stdin()
         .read_line(&mut guess)
         .expect("Failed to read line");
        
        let guess = guess.trim().to_uppercase();
        if guess.is_empty() {
            println!("Goodbye!");
            break;
        }
        if guess == "Q" {
            println!("Goodbye!");
            break;
        }
        match rules.get(guess.as_str()) {
            Some(_) => (),
            None => {
                println!("Invalid input, please enter R, P, S or q to quit.");
                continue;
        },
    }
        
        let t = roll(ai, &guess, &rules);
        println!(" AI {ai} vs {guess} ... and {}", msg.get(&t).unwrap());
    }

}

fn roll(ai: &str, guess: &str, rules: &HashMap<&'static str, &'static str>) -> i32 {
    if ai == guess {
        return 0;
    }

    if rules.get(guess).unwrap() == &ai {
        return -1;
    }
    
  
    return 1;
    
}

