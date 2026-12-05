mod day01;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (part1, part2) = day01::run()?;
    println!("{part1}");
    println!("{part2}");
    Ok(())
}
