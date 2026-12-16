use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd,dir] if cmd=="export" => {
            let path=Path::new(dir).join("ProximityCord.theme.css");
            fs::File::create_new(&path)?.write_all(include_bytes!("../ProximityCord.theme.css"))?;
            println!("{}",path.display());
        }
        [file] => {
            let name=Path::new(file).file_name().and_then(|n|n.to_str()).filter(|n|n.to_lowercase().ends_with(".css")).ok_or_else(||io::Error::other("Expected a CSS file"))?;
            println!("{}",proximitycord::metadata(&fs::read_to_string(file)?,name));
        }
        [] => println!("ProximityCord Theme Tool\n  proximitycord export <themes-directory>\n  proximitycord <file.theme.css>"),
        _ => return Err(io::Error::other("Invalid arguments"))
    }
    Ok(())
}
