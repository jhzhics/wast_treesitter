use wat_parser;
use tree_sitter::Parser;
use std::io::{self, Read};

fn print_usage() {
    eprintln!("Usage: cat <file.wat> | {} ", std::env::args().next().unwrap());
}

fn main() {
    if std::env::args().any(|arg| arg == "--help") {
        print_usage();
        std::process::exit(0);
    }
    if atty::is(atty::Stream::Stdin) {
        print_usage();
        std::process::exit(1);
    }

    let mut parser = Parser::new();
    parser.set_language(&wat_parser::LANGUAGE.into()).expect("Error loading Wat grammar");

    let mut source_code = String::new();
    io::stdin().read_to_string(&mut source_code).expect("Failed to read from stdin");
    
    let tree = parser.parse(source_code.clone(), None).unwrap();
    
    print!("{}", tree.root_node().to_sexp());
}
