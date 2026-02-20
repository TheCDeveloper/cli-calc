mod calculator;
use calculator::CalculatorShell;


fn main() {
    println!("cli-calculator\n");
    let mut shell = CalculatorShell::new(">>>");

    while shell.tick() {}
}
