// macro which says hello
macro_rules! say_hello {
    () => {
        println!("Hello from macro");
    }
}

fn main() {
    println!("Hello World!");
    say_hello!();
}

#[macro_export]
macro_rules! avec {
    () => {
        Vec::new();
    };
    ($($element:expr),+ $(,)?) => {{
        let mut vs = Vec::new();
        $(vs.push($element);)+
        vs
    }};
    ($element:expr; $count:expr) => {{
        let count = $count;
        let mut vs = Vec::with_capacity(count);
        let x = $element;
        // for _ in 0..count {
        //     vs.push(x.clone());
        // }
        // vs.extend(std::iter::repeat(x).take(count));
        vs.resize(count,x);
        vs
    }}
}

#[test]
fn empty_vec(){
    let v: Vec<u32> = avec![];
    assert!(v.is_empty());
}

#[test]
fn single(){
    let v: Vec<u32> = avec![24];

    assert!(!v.is_empty());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0], 24);
}

#[test]
fn double(){
    let v: Vec<u32> = avec![24, 34];

    assert!(!v.is_empty());
    assert_eq!(v.len(), 2);
    assert_eq!(v[1], 34);
}

#[test]
fn trailing(){
    let v: Vec<u32> = avec![24, 34, 23, 3, 4, 4, 4, 5, 6, 6, 5, 6, 75, 54, 54, 2, 4, 24, 34, 244, 32, 34];

    assert!(!v.is_empty());
    assert_eq!(v.len(), 22);
    assert_eq!(v[1], 34);
}

#[test]
fn clone_4(){
    let v: Vec<u32> = avec![32; 4];

    assert!(!v.is_empty());
    assert_eq!(v.len(), 4);
    assert_eq!(v[1], 32);
}

#[test]
fn clone_take_4(){
    let mut u = Some(32);
    let v: Vec<u32> = avec![u.take().unwrap(); 4];

    assert!(!v.is_empty());
    assert_eq!(v.len(), 4);
    assert_eq!(v[1], 32);
}