fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("espidf") {
        // Last, so that the password is not in the output of a build that failed.
        let password = wifi_password();
        embuild::espidf::sysenv::output();
        println!("cargo:rustc-env=WIFI_PASSWORD={password}");
    }
}

fn wifi_password() -> String {
    println!("cargo:rerun-if-changed=.env");
    let file = std::fs::read_to_string(".env").unwrap_or_else(|_| {
        stop("firmware/rust/.env is missing. Copy .env.example to .env and set your password.")
    });
    let password = file
        .lines()
        .find_map(|line| line.trim().strip_prefix("WIFI_PASSWORD="))
        .unwrap_or_else(|| stop("firmware/rust/.env has no line WIFI_PASSWORD=..."));
    if !(8..=63).contains(&password.len()) || !password.bytes().all(|b| (b' '..=b'~').contains(&b))
    {
        stop("WIFI_PASSWORD in firmware/rust/.env must have 8 to 63 plain characters.");
    }
    password.to_string()
}

fn stop(message: &str) -> ! {
    eprintln!("\n{message}\n");
    std::process::exit(1)
}
