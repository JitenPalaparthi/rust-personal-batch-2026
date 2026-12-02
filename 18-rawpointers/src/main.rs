fn main() {
    let r1: &i32 = &100; // literal so in DS
    let r2: &mut i32 = &mut 100; //

    // let r3: &mut i32 = r1;

    //*r3 = 200;

    println!("address of r1:{:p} address of r2:{:p}", r1, r2);

    // RAW pointers
    // const T* -> Immutability
    // T* -> Mutability

    let num = 100; // value

    let r: &i32 = &num; // reference

    let ptr = r as *const i32; // immutable raw pointer , Immurable raw pointer

    println!("Address:{:p}", ptr); //

    // dereferencing

    unsafe {
        println!("{}", *ptr);
    }

    // Murable raw pointer

    let mut num = 100;

    let ptr = &mut num as *mut i32; // Mutable raw pointer

    // dereference by changing the value that the pointer points to

    unsafe {
        *ptr = 200;
    }
    println!("{}", num);
}

// is a reference a pointer --> Yes and No, reference is an address but not equallent to a original pointer
