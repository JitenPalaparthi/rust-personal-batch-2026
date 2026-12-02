fn main() {
    let mut num: i32 = 42;
    {
        // let num1 = &num; // immutable
        // let num2 = &num; // immutable
        let r: &mut i32 = &mut num; // mutable

        *r = 100;

        // println!("{} {}", r, num1);
        println!("{}", r);
    }

    let num1 = &num; // immutable
    let num2 = &num; // immutable

    println!("{} {} {} ", num, num1, num2);
    increment(&mut num);
    increment(&mut num);
    increment(&mut num);
    increment(&mut num);
    println!("{}", num);
}

// borrowing
// There can be any number of immutable borrows
// OR
// There can be only one mutable borrow with in a scope

fn increment(n: &mut i32) {
    *n += 1;
}
