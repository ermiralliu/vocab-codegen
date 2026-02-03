use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use quote::{format_ident, quote};

fn main() {
    // 1. Define where the file will go
    let dest_path = Path::new("./src/generated_consts.rs");
    let mut f = File::create(&dest_path).unwrap();

    let mut vocab_content = fs::read_to_string("./word_somewhat_prepared.txt").expect("where is it?");
    
    let mut indices: Vec<u32> = std::iter::once(0)
        .chain(vocab_content.match_indices('\n').map(|(i, _)| i as u32))
        .collect();
    let mut iterator = indices.iter_mut().enumerate();
    iterator.next();
    iterator.for_each(|(i,x)| { *x = *x - i as u32 +1 });
    
    vocab_content.retain(|c| c != '\n');
    let vocab_arr = vocab_content.as_bytes();
    let vocab_len = vocab_content.len();
    // let vocab_content = vocab_content.as_bytes();

    // 2. Logic to generate your data
    let name = "DYNAMIC_VERSION";
    let value = "1.2.3";

    let name = format_ident!("{}", name);

    let mut array = Vec::new();
    array.push(1);
    array.push(2);
    array.push(12347);
    let indices_len = indices.len();

    // 3. Use the quote macro to generate the tokens
    let tokens = quote! {
        pub const #name: &str = #value;

        pub const ARRAY: [i32; 3] = [#(#array),*];

        pub const VOCAB: [u8; #vocab_len] = [#(#vocab_arr),*]; 
        pub const OFFSET_INDICES: [u32; #indices_len] = [#(#indices),*];
        
        pub fn generated_hello() {
            println!("Hello from the generated code!");
        }
    };

    // 4. Write to the file
    f.write_all(tokens.to_string().as_bytes()).unwrap();

    // 5. Tell Cargo to rerun if build.rs or the data source changes
    println!("cargo:rerun-if-changed=build.rs");
}
