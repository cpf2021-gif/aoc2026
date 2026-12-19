mod day01;
mod day02;
mod day03;
mod day04;
mod day05;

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
        Some("3") => {
            let (part1, part2) = day03::run()?;
            println!("{part1}");
            println!("{part2}");
        }
        Some("4") => {
            let (part1, part2) = day04::run()?;
            println!("{part1}");
            println!("{part2}");
        }
        Some("5") => {
            let (part1, part2) = day05::run()?;
            println!("{part1}");
            println!("{part2}");
        }
        Some(_) => return Err("usage: cargo run -- [1|2|3|4|5]".into()),
    }

    Ok(())
}
