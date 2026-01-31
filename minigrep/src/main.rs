use std::env;
use std::fs;
use std::process;
use std::error::Error;
use minigrep::search;
use minigrep::search_case_insensitive;

fn main() {
    let args: Vec<String> = env::args().collect();
    // let config: Config = parse_configs(&args);
    let config = Config::build(&args).unwrap_or_else(|err|{
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // run(config);
    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}    

pub struct Config {
    pub search_query: String,
    pub filename: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(args: &Vec<String>) -> Result<Config, &'static  str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }
        let search_query = args[1].clone();
        let filename = args[2].clone();
        let ignore_case = env::var("IGNORE_CASE").is_ok();
        Ok(Config {
            search_query,
            filename,
            ignore_case,
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filename)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.search_query, &contents)
    } else {
        search(&config.search_query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}

// fn run(config: Config) {
//     let contents = fs::read_to_string(config.filename)
//         .expect("Failed to read  file content");
//     println!("with text:\n{contents}");
// }

// fn parse_configs(args: &Vec<String>) -> Config {
//     let search_query = args[1].clone();
//     let filename = args[2].clone();

//     Config { search_query, filename }
// }