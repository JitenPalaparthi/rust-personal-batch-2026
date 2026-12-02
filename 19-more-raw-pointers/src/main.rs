fn main() {
    let mut num = 100;

    let ptr1: *mut i32 = &mut num as *mut i32;
    let ptr2: *mut i32 = &mut num as *mut i32;

    unsafe {
        *ptr1 += 1;
        *ptr2 += 1;
    }
    println!("{}", num);

    let mut num = 100;

    let ptr: *mut i32 = &mut num;

    // convert ptr to mutable reference

    let r1: &mut i32 = unsafe { &mut *ptr };
    let r2: &mut i32 = unsafe { &mut *ptr };

    *r1 = 500;
    println!("{}", num);

    *r2 = 1000;

    println!("{}", num);

    // Null pointers

    let ptr: *const i32 = std::ptr::null();

    let mut_ptr: *mut i32 = std::ptr::null_mut();

    // dereference a null pointer, which is always an issue even in c,c++ it may give garbage values or undefined behaviour

    unsafe {
        println!("{}", *ptr);
        println!("{}", *mut_ptr);
    }
}
