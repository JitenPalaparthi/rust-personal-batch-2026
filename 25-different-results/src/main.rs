use std::env;
use std::error::Error;
use std::fs;
use std::net::IpAddr;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", env::current_dir());

    let path = Path::new("input.txt");

    println!("exists:{}", path.exists());

    println!("is file:{}", path.is_file());

    let contents = fs::read_to_string("input.txt")?;

    println!("{}", contents);

    let number: i32 = contents.trim().parse()?;

    println!("number:{:?}", number);

    // let result = match divide(100, 20) {
    //     Ok(v) => {
    //         println!("{v}");
    //         //Ok(())
    //     }
    //     Err(error) => {
    //         return Err(From::from(error));
    //     }
    // };

    let result = divide(20, 5)?;
    println!("{}", result);

    Ok(())
    // match result {
    //     Ok(()) => println!("data"),
    //     Err(e) => println!("{:?}", e),
    // }
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Divide by zero".to_string());
    }
    return Ok(a / b);
}
