fn main() {
    println!("Hello, world!");

    /********* Simple Addition Function */
    // let add_value: u32 = add(24, 46);
    // println!("The addition of 24 and 46 is {add_value}");

    /******* Overflow - Panic */
    // let mut num: i8 = 124;
    // for i in 0..100 {
    //     num += 127;
    // }
    // print!("Number: {}", num);

    /*************** Data Types *********/
    // i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize for Integers
    // f32, f64 for Floats
    // bool true or false for Boolean

    /************ Boolean example *************/
    // let is_male = true;
    // let is_above_18 = true;

    // if is_male {
    //     println!("You are a male");

    // } else {
    //     println!("You are not a male");
    // }

    // if is_male && is_above_18 {
    //     print!("You are a legal male");
    // }

    /************* String Example ***********/
    // let greeting = String::from("hello world");
    // println!("{}", greeting);

    /************* Array Example ***********/
    // let arr: [i32; 5] = [1, 2, 3, 4, 5];
    // println!("{}", arr.len());

    /********** Vector Example *******/
    // let mut xs = vec![1, 2, 3];
    // println!("{}", xs.len());
    // xs.push(4);
    // print!("{}", xs.len());

    /*********** For loop example ***********/
    // for i in 0..100 {
    //     println!("index is {i}");
    // }
    // let str = String::from("Sarthak Mahajan");
    // println!("First name is {}", get_first_name(str));

    /*************** Immutable Example all things are immutable in rust bydefault **************/
    // The below doesn't compile and show error
    // let x = 5;
    // println!("The value of x is: {x}");
    // x = 6; // Error: cannot mutate immutable variable `x`
    // println!("The value of x is: {x}");

    // The below code compile and work due to addition of mut
    // let mut x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x isa {x}");

    /************ Borrowing ***********/
    // let str = String::from("Harkirat");
    // let ref1 = &str;
    // let ref2 = &str;

    // println!("{} {}", ref1, ref2);

    // let mut str = String::from("Harkirat");
    // let ref1 = &mut str;
    // let ref2 = &str;

    // println!("{} {}", ref1, ref2);

    // let mut str = String::from("Harkirat");
    // let ref1 = &mut str;
    // ref1.push_str("Singh");
    // let ref2 = &str;

    // println!("{} ", ref2);

    // let str = String::from("Hello, World");
    // let len = calculate_length(&str);
    // println!("The len of the string '{str}' is {len}");

    // let mut str = String::from("Hello, ");
    // append_text(&mut str);
    // println!("{}", str);
}

/************* Append Text ***********/
// fn append_text(str: &mut String) {
//     str.push_str("World");
// }

/**************** Calculate Length **********/
// fn calculate_length(str: &String) -> usize{
//     str.len()
// }

/********* Addition func ***********/
// fn add(a: u32, b: u32) -> u32 {
//     a + b
// }

/************** Get First Name **********/
// fn get_first_name(str: String) -> String {
//     let mut first_name = String::from("");
//     for c in str.chars() {
//         if c == ' ' {
//             break;
//         }
//         first_name.push(c);
//     }
//     return first_name;
// }
