use std::io;
use std::io::Write;


pub struct CalculatorShell {
    input: String,
    prompt: String,

    stdin: io::Stdin,
    stdout: io::Stdout
}

impl CalculatorShell {
    pub fn new(prompt: &str) -> CalculatorShell {
        CalculatorShell {
            input: String::new(),
            prompt: prompt.to_string(),

            stdin: io::stdin(),
            stdout: io::stdout()
        }
    }


    pub fn tick(&mut self) -> bool {
        self.input.clear();

        print!("{} ", self.prompt);
        match self.stdout.flush() {
            Ok(_) => {},
            Err(_) => return false
        }

        match self.stdin.read_line(&mut self.input) {
            Ok(_) => {},
            Err(_) => return false
        }

        if self.input.trim().to_lowercase() == "exit" {
            return false
        }

        self.compute();

        true
    }


    fn compute(&mut self) {
        let mut tokens = Vec::<String>::new();
        let mut start = 0;
        let mut i = 0;

        for c in self.input.chars() {
            if "+-*/()".contains(c) {
                let token = &self.input[start..i].trim();
                if token.trim().is_empty() {
                    continue;
                }

                tokens.push(token.to_string());
                tokens.push(c.to_string());

                start = i + 1
            }

            i += 1;
        }

        let token = &self.input[start..i].trim();
        tokens.push(token.to_string());

        println!("Tokens: {:?}", tokens);
    }
}
