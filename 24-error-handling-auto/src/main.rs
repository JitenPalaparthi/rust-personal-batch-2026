fn main() -> Result<(), String> {
    let d = divide(20, 10)?; // Propagating the error
    println!("division:{}", d);

    let age = 15;
    let r = is_eligible(age)?;
    println!("Eligible");

    Ok(())
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Divide by zero".to_string());
    }
    return Ok(a / b);
}

fn is_eligible(age: u8) -> Result<bool, String> {
    if age < 18 {
        return Err(String::from("Age must be at least 18 years"));
    }
    Ok(true)
}
