use proximitycord::studio;
use std::{env, io, path::Path};
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd,dir] if cmd=="export" => {
            studio::export(Path::new(dir),studio::BASE)?;
            println!("{}",Path::new(dir).join("ProximityCord.theme.css").display());
        }
        [cmd,dir] if cmd=="verify" => {
            studio::verify(Path::new(dir))?;
            println!("Phoenix Stable 2.0.101652 | Discord.exe SHA-256 OK");
        }
        [file] => println!("{}",studio::inspect(Path::new(file))?),
        [] => println!("ProximityCord\n  proximitycord verify <phoenix-directory>\n  proximitycord export <themes-directory>\n  proximitycord <file.theme.css>"),
        _ => return Err(io::Error::other("Invalid arguments"))
    }
    Ok(())
}
