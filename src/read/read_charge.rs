use super::scanner::Scanner;
use crate::feature::Charge;

/// Reads a number with one or two digits. The second digit is left alone if it
/// would make the number larger than 15.
fn lex_fifteen(scanner: &mut Scanner) -> Option<i8> {
    let mut value = peek_digit(scanner)?;
    scanner.pop();

    if let Some(digit) = peek_digit(scanner) {
        if value * 10 + digit <= Charge::MAX {
            scanner.pop();
            value = value * 10 + digit;
        }
    }

    Some(value)
}

fn peek_digit(scanner: &Scanner) -> Option<i8> {
    let digit = scanner.peek()?.to_digit(10)?;

    Some(i8::try_from(digit).expect("digit as i8"))
}

/// Reads the signs that repeat `sign`, which was already read, and returns how many
/// there are in total. Signs after the fifteenth are left alone.
fn count_signs(scanner: &mut Scanner, sign: char) -> i8 {
    let mut count = 1;
    while count < Charge::MAX && scanner.peek() == Some(sign) {
        scanner.pop();
        count += 1;
    }

    count
}

/// Reads a charge, either with a number, as in `[Fe+3]`, or with repeated signs, as
/// in `[Fe+++]`. A charge of 0, as in `[C+0]`, is the same as no charge.
pub fn read_charge(scanner: &mut Scanner) -> Option<Charge> {
    let sign = scanner.peek().filter(|sign| matches!(sign, '+' | '-'))?;
    scanner.pop();

    let size = lex_fifteen(scanner).unwrap_or_else(|| count_signs(scanner, sign));
    let value = if sign == '-' { -size } else { size };

    (value != 0).then(|| Charge::new(value).expect("valid Charge"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    /// What may come after a charge in a bracket atom, and some things that may not.
    const AFTER: [&str; 5] = ["", "]", ":1", "X", "H"];

    /// Reads `input` and checks the charge and how many characters were used.
    fn check(input: &str, expected: i8, used: usize) {
        let mut scanner = Scanner::new(input);

        assert_eq!(
            read_charge(&mut scanner),
            Charge::new(expected),
            "{input:?}"
        );
        assert_eq!(scanner.cursor(), used, "{input:?}");
    }

    #[test]
    fn none() {
        for input in ["", "]", "X", "1", "15", "H", ":1", "@"] {
            let mut scanner = Scanner::new(input);

            assert_eq!(read_charge(&mut scanner), None, "{input:?}");
            assert_eq!(scanner.cursor(), 0, "{input:?}");
        }
    }

    #[test]
    fn sign_and_number() {
        // every charge from `+1` to `+15` and from `-1` to `-15`
        for value in 1..=Charge::MAX {
            let used = 1 + value.to_string().len();

            for after in AFTER {
                check(&format!("+{value}{after}"), value, used);
                check(&format!("-{value}{after}"), -value, used);
            }
        }
    }

    #[test]
    fn zero() {
        for (input, used) in [("+0", 2), ("-0", 2), ("+00", 3), ("-00", 3), ("+000", 3)] {
            let mut scanner = Scanner::new(input);

            assert_eq!(read_charge(&mut scanner), None, "{input:?}");
            assert_eq!(scanner.cursor(), used, "{input:?}");
        }
    }

    #[test]
    fn signs_only() {
        // every charge from `+` to fifteen `+`, and the same for `-`
        for value in 1..=Charge::MAX {
            let used = usize::try_from(value).expect("value as usize");

            for after in AFTER {
                check(&format!("{}{after}", "+".repeat(used)), value, used);
                check(&format!("{}{after}", "-".repeat(used)), -value, used);
            }
        }
    }

    #[test]
    fn stops_at_the_end_of_the_charge() {
        // (input, charge, characters used)
        let cases = [
            // a second digit only counts for 10 to 15
            ("+16", 1, 2),
            ("+19", 1, 2),
            ("+20", 2, 2),
            ("+95", 9, 2),
            ("-16", -1, 2),
            ("-20", -2, 2),
            // there is no third digit
            ("+100", 10, 3),
            ("+150", 15, 3),
            ("-150", -15, 3),
            // a zero in front counts as a digit
            ("+01", 1, 3),
            ("-09", -9, 3),
            ("+015", 1, 3),
            // at most fifteen signs, and only if they are the same
            ("++++++++++++++++", 15, 15),
            ("----------------", -15, 15),
            ("+-", 1, 1),
            ("-+", -1, 1),
            ("+++-", 3, 3),
            // either a number or more signs
            ("++2", 2, 2),
            ("--2", -2, 2),
            ("+2+", 2, 2),
            ("-2-", -2, 2),
        ];

        for (input, expected, used) in cases {
            check(input, expected, used);
        }
    }

    #[test]
    fn reads_what_charge_writes() {
        for value in (Charge::MIN..=Charge::MAX).filter(|&value| value != 0) {
            let written = Charge::new(value).expect("charge").to_string();

            check(&written, value, written.len());
        }
    }
}
