use generated_consts::{OFFSET_INDICES, VOCAB};

pub mod generated_consts;

fn main() {
    println!("Hello, world!");
    for i in 0..10 {
        let word1 = &VOCAB[OFFSET_INDICES[i] as usize..OFFSET_INDICES[i+1] as usize];
        let word = std::str::from_utf8(word1).unwrap();
        println!("{word}");
    }
}
