fn main() -> Result<(), String> {
    let age: u8 = 19;

    // if age < 18 {
    //     return Err(String::from("Age must be at least 18 years"));
    // }
    // println!("Eligible");

    // call a fresh function

    let mut error_string = "".to_string();

    let result = is_eligible(age);
    match result {
        Err(e) => {
            error_string = e;
        }
        Ok(_) => {
            println!("Eligible");
            // return Ok(());
        }
    }

    match divide(100, 20) {
        Err(e) => {
            error_string = e;
        }
        Ok(d) => {
            println!("division:{}", d);
        }
    }

    if error_string == "" {
        Ok(())
    } else {
        Err(error_string.to_string())
    }
}

fn is_eligible(age: u8) -> Result<bool, String> {
    if age < 18 {
        return Err(String::from("Age must be at least 18 years"));
    }
    Ok(true)
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Divide by zero".to_string());
    }
    return Ok(a / b);
}

// There is not try catch block in rust
// Result<T,E> Enum
//  pub enum Result<T, E> {
//     Ok( /* … */ ),
//     Err( /* … */ ),
// }
//
// int main(){
//
// return 0;
// }
