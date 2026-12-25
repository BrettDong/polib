use polib::po_file;
use std::env;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let (input_file, output_file) = match (env::args().nth(1), env::args().nth(2)) {
        (Some(input_file), Some(output_file)) => (input_file, output_file),
        _ => {
            println!("Usage: cargo run --example filter -- <input.po> <output.po>");
            return Ok(());
        }
    };
    let mut catalog = po_file::parse(Path::new(&input_file))?;
    let mut filtered: usize = 0;
    catalog.retain(|message| {
        let keep = message.is_translated() && !message.is_fuzzy();
        if !keep {
            filtered += 1;
        }
        keep
    });
    po_file::write_to_file(&catalog, Path::new(&output_file))?;
    println!("{} untranslated or fuzzy translations removed.", filtered);
    Ok(())
}
