use std::io::{IsTerminal, Read};

use heck::*;

fn main() {
    let (case, input) = parse_args();
    let output = convert(input, case);
    print(output);
}

fn parse_args() -> (Case, String) {
    let mut args = std::env::args().skip(1);

    let case = match args.next().as_deref() {
        Some(arg) => Case::from(arg),
        None => exit_with_error("Please provide a case to convert to."),
    };

    let input = match args.collect::<Vec<_>>().as_slice() {
        [] => read_input_from_stdin(),
        args => args.join(" "),
    };

    (case, input)
}

fn read_input_from_stdin() -> String {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    input
}

fn convert(string: String, case: Case) -> String {
    match case {
        Case::Kebab => string.to_kebab_case(),
        Case::LowerCamel => string.to_lower_camel_case(),
        Case::Pascal => string.to_pascal_case(),
        Case::Sentence => string.to_sentence_case(),
        Case::ShoutyKebab => string.to_shouty_kebab_case(),
        Case::ShoutySnake => string.to_shouty_snake_case(),
        Case::Snake => string.to_snake_case(),
        Case::Title => string.to_title_case(),
        Case::Train => string.to_train_case(),
        Case::UpperCamel => string.to_upper_camel_case(),
    }
}

fn print(output: String) {
    match std::io::stdout().is_terminal() {
        true => println!("{output}"),
        false => print!("{output}"),
    }
}

enum Case {
    Kebab,
    LowerCamel,
    Pascal,
    /// Basic capitalization, like this very sentence.
    Sentence,
    ShoutyKebab,
    ShoutySnake,
    Snake,
    Title,
    Train,
    UpperCamel,
}

impl From<&str> for Case {
    fn from(string: &str) -> Self {
        match string {
            "kebab" => Self::Kebab,
            "lower_camel" => Self::LowerCamel,
            "pascal" => Self::Pascal,
            "sentence" => Self::Sentence,
            "shouty_kebab" => Self::ShoutyKebab,
            "shouty_snake" => Self::ShoutySnake,
            "snake" => Self::Snake,
            "title" => Self::Title,
            "train" => Self::Train,
            "upper_camel" => Self::UpperCamel,
            string => exit_with_error(format!(r#"Invalid case: "{string}""#)),
        }
    }
}

fn exit_with_error(message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}
