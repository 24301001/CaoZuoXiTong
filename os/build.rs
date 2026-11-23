use std::fs::{read_dir, File};
use std::io::{Result, Write};

const TARGET_PATH: &str = "../user/target/riscv64gc-unknown-none-elf/release/";

fn main() {
    println!("cargo:rerun-if-changed=../user/src/bin");
    println!("cargo:rerun-if-changed={TARGET_PATH}");
    insert_app_data().unwrap();
}

fn insert_app_data() -> Result<()> {
    let mut apps: Vec<String> = read_dir("../user/src/bin")?
        .map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".rs").unwrap().to_string()
        })
        .collect();
    apps.sort();

    let mut file = File::create("src/link_app.S")?;
    writeln!(
        file,
        ".align 3\n.section .data\n.global _num_app\n_num_app:\n    .quad {}",
        apps.len()
    )?;

    for i in 0..apps.len() {
        writeln!(file, "    .quad app_{i}_start")?;
    }
    writeln!(file, "    .quad app_{}_end", apps.len() - 1)?;

    for (i, name) in apps.iter().enumerate() {
        println!("app_{i}: {name}");
        writeln!(
            file,
            "\n.section .data\n.global app_{i}_start\n.global app_{i}_end\napp_{i}_start:\n    .incbin \"{TARGET_PATH}{name}.bin\"\napp_{i}_end:"
        )?;
    }
    Ok(())
}
