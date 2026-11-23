#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut sum = 0u32;
    for number in 1..=100 {
        sum += number;
    }
    println!("Sum of 1..=100 = {}", sum);
    if sum == 5050 { 0 } else { 1 }
}
