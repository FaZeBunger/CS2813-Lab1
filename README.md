# IMPORTANT 
Because I'm using rust, uploading the source file through canvas is not simple unless uploading the binary directly. 
Thus, I've added the link a public repository with the source code for this lab. You may either run this project by cloning the repo
and following the instructions below. If you would prefer to use the files I have uploaded in canvas, you may create your own rust project
and copy the src code and build, results should be the same.

*Link*: https://github.com/FaZeBunger/CS2813-Lab1.git

# Before you run
- Please make sure cargo/rustc is installed before continuing. 

# How to run
- Use `cargo run` inside the project directory to run the program.
- (Optionally) Use `cargo build` to build the binary and run it directly. The binary will be created in ./target.

# Overview and Expected Results
This project is meant to evaluate two simple propositions, "For all x, x is even OR x > 0" and "There exists an x such that, x is even and x < 0"
The truth table for these propositions is false, true respectively. 
This program correctly determines the truth value of both statements and prints the answers.
