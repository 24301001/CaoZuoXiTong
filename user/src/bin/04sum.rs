#![no_std]
#![no_main]
 
#[macro_use]
extern crate user_lib;
 
#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut sum: usize = 0;
    for i in 1..=100 {
        sum += i;
    }
    println!("Test new app OK! sum(1..=100) = {}", sum);
    0
}