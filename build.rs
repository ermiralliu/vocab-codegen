use std::fs::File;
use std::io::Write;
use std::path::Path;
use quote::{format_ident, quote};

fn main() {
    // 1. Define where the file will go
    let dest_path = Path::new("./src/generated_consts.rs");
    let mut f = File::create(&dest_path).unwrap();

    // 2. Logic to generate your data
    let name = "DYNAMIC_VERSION";
    let value = "1.2.3";

    let name = format_ident!("{}", name);

    let mut array = Vec::new();
    array.push(1);
    array.push(2);
    array.push(12347);

    // 3. Use the quote macro to generate the tokens
    let tokens = quote! {
        pub const #name: &str = #value;

        pub const ARRAY: [i32; 3] = [#(#array),*];
        
        pub fn generated_hello() {
            println!("Hello from the generated code!");
        }
    };

    // 4. Write to the file
    f.write_all(tokens.to_string().as_bytes()).unwrap();

    // 5. Tell Cargo to rerun if build.rs or the data source changes
    println!("cargo:rerun-if-changed=build.rs");
}
