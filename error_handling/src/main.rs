use std::fs::File;
use std::io::ErrorKind;

fn main() {
    println!("Hello, world!");

    // unrecoverable error like panic!
    // panic!("Program panicked!");

    // let v = vec![1, 2, 3];

    // v[99]; // program panic happens as 100 element doesn't exists in vector v


    // Recoverable Errors (Result enum with ok and err)
    // let greeting_file_result = File::open("hello.txt");

    // check file if exists else panic the program with error
    // let greeting_file = match greeting_file_result {
    //     Ok(file) => file,
    //     Err(error) => panic!("Error while opening file : {error:?}"),
    // };

    // check file if file doesn't exists create new else panic the program 
    // let greeting_file = match greeting_file_result {
    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(fc) => fc,
    //             Err(e) => panic!("Error while creating a file: {e:?}"),
    //         },
    //         _ => panic!("Error while opening the file: {error:?}") 
    //     },
    // };

    // use unwrap method same as match
    // let greeting_file = File::open("hello1.txt").unwrap();

    // use expect for better message 
    let greeting_file = File::open("hello1.txt")
                           .expect("Hello1.txt doesn't exists in this project");

    // use unwrap_or_else method
    let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating with file: {error:?}");
            })
        } else {
            panic!("Problem with file opening: {error:?}");
        }
    });

}
