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
