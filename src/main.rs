use std::io::Read;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let input = if args.len() > 1 {
        std::fs::read_to_string(&args[1])?
    } else {
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer)?;
        buffer
    };

    let rust_code = lametta_rs::transpile_source(&input)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;

    if args.len() > 2 {
        std::fs::write(&args[2], rust_code)?;
    } else {
        println!("{}", rust_code);
    }

    Ok(())
}
