use std::{cmp::PartialOrd};

/********* Use of Generics in Structs ***********/
#[derive(Debug)]
struct Point<T>{
    x: T,
    y: T,
}

#[derive(Debug)]
struct Point2<X1, Y1>{
    x: X1,
    y: Y1,
}

/********* Use of Generics in Enums ***********/
// enum Option<T> {
//     Some(T),
//     None,
// }

enum Result <T, E> {
    Ok(T),
    Err(E),
}

/********* Use of Generics in Method Definitions ***********/
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &T {
        &self.y
    }
}

impl<X1, Y1> Point2<X1, Y1> {
    fn mixup<X2, Y2>(self, other: Point2<X2, Y2>) -> Point2<X1, Y2> {
        Point2 {
            x: self.x,
            y: other.y,
        }
    }
}

fn main() {
    /***** Code Duplication ****/
    // let number_list = vec![12, 34, 342, 123, 45, 134, 56, 23, 245, 554, 242, 231, 22, 44];
    // let mut largest = &number_list[0];
    // for number in &number_list {
    //     if largest < number {
    //         largest = number;
    //     }
    // }

    // println!("The largest number is {largest:?}");

    // let number_list = vec![12, 34, 342, 123, 45, 56, 23, 54, 242, 231, 22, 44];
    // let mut largest = &number_list[0];
    // for number in &number_list {
    //     if largest < number {
    //         largest = number;
    //     }
    // }

    // println!("The largest number is {largest:?}");

    /****** Make function to remove code duplication  ******/
    // let number_list = vec![12, 34, 342, 123, 45, 134, 56, 23, 245, 554, 242, 231, 22, 44];

    // let result = find_largest_number(&number_list);
    // println!("The largest number is {result:?}");

    // let number_list = vec![12, 34, 342, 123, 45, 56, 23, 54, 242, 231, 22, 44];

    // let result = find_largest_number(&number_list);
    // println!("The largest number is {result:?}");

    // let char_list = vec!['y', 'm', 'a', 'q'];

    // let result = largest_char(&char_list);
    // println!("The largest char is {result}");

    /************* GENERICS **************/
    // In above code where we remove the code duplication but still we need to make a different function for finding the largest char although the code will be same only there types are different here comes the generics to create one function generic types that can be used in both cases

    let number_list = vec![12, 34, 342, 123, 45, 56, 23, 54, 242, 231, 22, 44];

    let result = largest(&number_list);
    println!("The largest number is {result:?}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {result}");

    // generic struct usage
    let point1 = Point{x: 5, y: 10};
    println!("The point1 is {:?}", point1);
    println!("Point1 p.x is {} and p.y is {}", point1.x, point1.y);

    // let point2 = Point{x: 5.0, y: 10.0};
    // println!("The point2 is {:?}", point2);

    // let point3 = Point{x: 5, y: 10.0}; // gets error as same generic type is being used in Point Struct
    // println!("The point3 is {:?}", point3);


    let point3 = Point2{x: 5, y: 10.0}; // This works fine as two different generics types is used
    println!("The point3 is {:?}", point3);

    // add generic function doesn't apply on all data types so we need to add trait bounds
    let add_number = add(2, 4);
    println!("Add number is {add_number}");

    // let add_string = add(String::from("Sarthak"), String::from("Rust")); // show error because the trait we bound with trait Add<String> doesn't implement on String

    // display elements 
    // it doesn't print elements without using the display traits and if we bound the display elements using Display trait then it will works only for cases where display trait works
    display_elements(10, 23);
    display_elements(String::from("Hello"), String::from("World"));
    // display_elements(point1, point1); // show errors because display traits doesn't apply on the structs enums etc.

    let new_vec = vec![12, 3, 4, 5, 23,45, 55];
    println!("The new vec first element is {}", first_element(new_vec).unwrap());
    println!("The biggest between {} and {} is {}", 12.0, 2.0, biggest_element(12.0, 2.0));
    println!("The biggest between {} and {} is {}", 'a', 'y', biggest_element('a', 'y'));
    println!("The biggest between {} and {} is {}", "Hey", "You", biggest_element("Hey", "You"));

}

/************ 
 * Generic for biggest element
 *  **************/
fn biggest_element<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    b
} 

/************ 
 * Generic for getting first element
 *  **************/
fn first_element<T>(v: Vec<T>) -> Option<T> {
    v.into_iter().nth(0)
} 

/************ 
 * Generic for print values
 *  **************/
fn display_elements<T: std::fmt::Display>(a: T, b: T) {
    println!("The value of a is {}", a);
    println!("The value of b is {}", b);
}

/************ 
 * Common Generic for add
 *  **************/
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    return a + b;
} 

/************ 
 * Common Generic function can be used for both integers and chars to find largest number **************/
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest_value = &list[0];

    for item in list {
        if item > largest_value {
            largest_value = item;
        }
    }

    largest_value
} 

/*********** Common function to remove code duplication *********/
fn find_largest_number(list: &[i32]) -> &i32 {
    let mut largest = &list[0];

    for number in list {
        if largest < number {
            largest = number;
        }
    };

    largest
}

/*********** function to find largest char *********/
fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];

    for number in list {
        if largest < number {
            largest = number;
        }
    };

    largest
}