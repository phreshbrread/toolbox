use std::{
    io::{self, Write},
    process, thread,
    time::{Duration, Instant},
};

pub fn read_line_as_string() -> Result<String, io::Error> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(input)
}

pub fn flushed_print<T: Into<Box<str>>>(str: T) {
    print!("{}", str.into());
    let _ = std::io::stdout().flush();
}

pub fn any_key_continue() {
    flushed_print("Press enter to continue.");
    let _ = io::stdin().read_line(&mut String::new());
}

pub fn die<T: Into<Box<str>>>(msg: T) -> ! {
    println!("{}", msg.into());
    any_key_continue();
    process::exit(1);
}

pub fn precise_interval_loop<F: FnMut()>(interval: Duration, mut task: F) {
    let mut next_tick = Instant::now();

    loop {
        next_tick += interval;

        // Run closure given to this function
        task();

        let now = Instant::now();
        if now < next_tick {
            thread::sleep(next_tick - now);
        } else {
            next_tick = now;
        }
    }
}
