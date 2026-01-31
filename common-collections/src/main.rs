use std::collections::HashMap;

fn main() {
    // create an empty vector 
    let mut v: Vec<i32> = Vec::new();  // type is necessary for empty vectors 
    let v1 = vec![1, 3, 4, 5, 6];  // not need to initialize the type as rust compiler infers on its own
    println!("Empty vector v is like {:#?}", v);
    println!("Initialized vector v1 is like {:#?}", v1);

    // update values to vec
    v.push(2); // make sure the v is mut
    v.push(3);
    v.push('3' as i32);  // get error on mismatch type like ---expected `i32`, found `char`---  we can use as i32 to fix that error but we get the value of '3' => 51
    println!("The vector v after adding values is like {:#?}", v);

    // reading values
    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // let does_not_exist = &v[100];  // here program panics is 
                    // thread 'main' panicked at src/main.rs:24:28:
                    // index out of bounds: the len is 3 but the index is 100
                    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    // println!("The doesn't exists value is {does_not_exist}");

    let does_not_exist: Option<&i32> = v.get(100); // here it shows None value instead of panics the programs
    match does_not_exist {
        Some(does_not_exist) => println!("The does not exist value is {:#?}", does_not_exist),
        None => println!("The value is none"), 
    }

    // let first = &v[0];
    // v.push(6); // mutable borrow occurs here
    // println!("The first element is: {first}"); // This error is due to the way vectors work: Because vectors put the values next to each other in memory, adding a new element onto the end of the vector might require allocating new memory and copying the old elements to the new space, if there isn’t enough room to put all the elements next to each other where the vector is currently stored.

    // iterating on the vector 
    for i in &v {
        println!("{i}");
    }

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let score = scores.get(&String::from("Red")).copied().unwrap_or(8);
    scores.entry(String::from("Red")).or_insert(10);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }
}    
