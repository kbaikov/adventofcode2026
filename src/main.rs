use std::env;
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn download(
    url: &str,
    cookie_file: &str,
    out_file: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let session = std::fs::read_to_string(cookie_file)?.trim().to_string();

    let client = reqwest::blocking::Client::new();
    dbg!(&url);
    dbg!(&session);
    let input_data = client
        .get(url)
        .header(reqwest::header::COOKIE, format!("session={}", session))
        .send()?
        .bytes()?;

    let mut out = File::create(Path::new(out_file))?;
    out.write_all(&input_data)?;

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let day = &args.iter().next().unwrap();
    let url = format!("https://adventofcode.com/2026/day/{day}/input");
    let session_cookie_file = "/home/kbaikov/.adventofcode.session";
    let out_file = format!("data/inputs/{day:0>2}.txt");

    if let Err(e) = download(&url, &session_cookie_file, &out_file) {
        eprintln!("download failed: {e}");
        std::process::exit(1);
    }
}
