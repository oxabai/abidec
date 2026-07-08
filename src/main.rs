mod decode;
#[cfg(test)]
mod tests;

use std::process::ExitCode;

use decode::decode_static;

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("abidec: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.len() != 2 {
        return Err("usage: abidec <type[,type...]> <hex-data>".to_string());
    }
    let types: Vec<String> = args[0]
        .split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    if types.is_empty() {
        return Err("at least one type is required".to_string());
    }
    let values = decode_static(&types, &args[1]).map_err(|error| error.to_string())?;
    for (index, value) in values.iter().enumerate() {
        println!("{index}: {} = {}", value.type_label, value.value);
    }
    Ok(())
}
