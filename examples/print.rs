use polib::po_file;
use std::env;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let path = match env::args().nth(1) {
        Some(str) => str,
        None => {
            println!("Usage: cargo run --example print -- <path to .po>");
            return Ok(());
        }
    };
    let catalog = po_file::parse(Path::new(&path))?;
    for message in catalog.messages() {
        if !message.is_translated() {
            continue;
        }
        if let Some(msgstr) = message.msgstr() {
            println!("{} => {}", message.msgid(), msgstr);
        } else if let Some(forms) = message.msgstr_plural() {
            println!("{} => {}", message.msgid(), forms.join(", "));
        }
    }
    Ok(())
}
