mod day01;
mod day02;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match std::env::args().nth(1).as_deref() {
        None | Some("1") => {
            let (part1, part2) = day01::run()?;
            println!("{part1}");
            println!("{part2}");
        }
        Some("2") => {
            let (part1, part2) = day02::run()?;
            println!("{part1}");
            println!("{part2}");
        }
        Some(_) => return Err("usage: cargo run -- [1|2]".into()),
    }

    Ok(())
}
