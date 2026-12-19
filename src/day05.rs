use std::collections::{HashSet, VecDeque};
use std::error::Error;
use std::fs;
use std::path::Path;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Result<Self, Box<dyn Error>> {
        let label = token
            .strip_prefix('[')
            .and_then(|label| label.strip_suffix(']'))
            .ok_or("expected a button in square brackets")?;

        match label {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ => {
                if let Some(factor) = label.strip_prefix('*') {
                    Ok(Self::Multiply(factor.parse()?))
                } else if let Some(divisor) = label.strip_prefix('/') {
                    Ok(Self::Divide(divisor.parse()?))
                } else if let Some((from, to)) = label.split_once("->") {
                    Ok(Self::Replace {
                        from: from.parse()?,
                        to: to.parse()?,
                    })
                } else {
                    Ok(Self::Append(label.parse()?))
                }
            }
        }
    }

    fn press(&self, value: u64) -> Result<u64, Box<dyn Error>> {
        match *self {
            Self::Append(suffix) => Ok(format!("{value}{suffix}").parse()?),
            Self::Multiply(factor) => value
                .checked_mul(factor)
                .ok_or_else(|| "display value overflow".into()),
            Self::Divide(divisor) => value
                .checked_div(divisor)
                .ok_or_else(|| "division by zero".into()),
            Self::Replace { from, to } => {
                let display = value.to_string();
                let replaced = display.replace(&from.to_string(), &to.to_string());
                Ok(replaced.parse()?)
            }
            Self::Octal => Ok(format!("{value:o}").parse()?),
            Self::Backspace => Ok(value / 10),
        }
    }
}

pub fn run() -> Result<(u64, u64), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/day_5_1.txt");
    let input = fs::read_to_string(path)?;
    let buttons = input
        .split_whitespace()
        .map(Button::parse)
        .collect::<Result<Vec<_>, _>>()?;
    let part1 = sum_reachable(&buttons)?;
    let part2 = sum_reachable_with_limit(&buttons)?;
    Ok((part1, part2))
}

fn sum_reachable(buttons: &[Button]) -> Result<u64, Box<dyn Error>> {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((value, presses)) = queue.pop_front() {
        if presses == 3 {
            continue;
        }

        for button in buttons {
            let next = button.press(value)?;
            if visited.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }

    Ok(visited.into_iter().sum())
}

fn sum_reachable_with_limit(buttons: &[Button]) -> Result<u64, Box<dyn Error>> {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(value) = queue.pop_front() {
        for button in buttons {
            let next = button.press(value)?;
            if next <= 9_999 && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    Ok(visited.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::{Button, sum_reachable, sum_reachable_with_limit};

    #[test]
    fn includes_displays_from_fewer_than_three_presses() {
        // Pressing [2] once, twice, and three times yields three distinct nonzero values.
        assert_eq!(sum_reachable(&[Button::Append(2)]).unwrap(), 246);
    }

    #[test]
    fn includes_displays_above_four_digits_in_part_one() {
        // The third press can produce 121212, which contributes to the sum.
        assert_eq!(
            sum_reachable(&[Button::Append(12)]).unwrap(),
            12 + 1_212 + 121_212
        );
    }

    #[test]
    fn appends_the_full_number_on_a_button() {
        // A label can contain more than one digit, all of which are appended.
        assert_eq!(Button::Append(12).press(7).unwrap(), 712);
    }

    #[test]
    fn reinterprets_octal_digits_as_the_new_display() {
        // The second press interprets the first press's display as decimal 173.
        let display = Button::Octal.press(123).unwrap();
        assert_eq!(display, 173);
        assert_eq!(Button::Octal.press(display).unwrap(), 255);
    }

    #[test]
    fn reaches_four_digits_but_cannot_exceed_the_display_limit() {
        // Four presses can reach 9999, and the fifth leaves the display there.
        assert_eq!(
            sum_reachable_with_limit(&[Button::Append(9)]).unwrap(),
            9 + 99 + 999 + 9_999
        );
    }

    #[test]
    fn counts_each_display_once_when_buttons_form_cycles() {
        // Backspace repeatedly returns to displays already reached by appending ones.
        let buttons = [Button::Append(1), Button::Backspace];
        assert_eq!(
            sum_reachable_with_limit(&buttons).unwrap(),
            1 + 11 + 111 + 1_111
        );
    }
}
