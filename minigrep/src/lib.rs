pub fn search<'a>(search_query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut result = Vec::new();

    for line in contents.lines() {
        if line.contains(search_query){
            result.push(line);
        }
    }
    result
}

pub fn search_case_insensitive<'a>(search_query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut result = Vec::new();
    let query = search_query.to_lowercase();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            result.push(line);
        }
    }
    result
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn case_sensitive(){
        let search_query = "duct";
        let contents = "/
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(search_query, contents));
    }

    #[test]
    fn case_insensitive() {
        let search_query = "rUst";
        let contents = "/
Rust:
safe, fast, productive.
Pick three.
Trust me.";
        
        assert_eq!(vec!["Rust:", "Trust me."], search_case_insensitive(search_query, contents))
    }
}