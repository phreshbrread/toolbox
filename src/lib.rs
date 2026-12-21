use std::io::{self, Write};

pub fn flushed_print<T>(str: T)
where
    T: Into<Box<str>>,
{
    print!("{}", str.into());
    let _ = std::io::stdout().flush();
}

pub fn read_line_as_string() -> Result<String, io::Error> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    Ok(input)
}

pub fn any_key_continue() {
    flushed_print("Press enter to continue.");
    let _ = io::stdin().read_line(&mut String::new());
}

pub fn die<T>(msg: T) -> !
where
    T: Into<Box<str>>,
{
    println!("{}", msg.into());
    any_key_continue();
    std::process::exit(1);
}
