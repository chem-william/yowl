use std::convert::TryInto;

use super::scanner::Scanner;
use crate::feature::Charge;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChargeToken {
    /// +n or -n, where n ∈ 0..=15
    Signed(i8),
    /// “++” → +2
    Plus2,
    /// “--” → −2
    Minus2,
    /// “+” → +1
    Plus1,
    /// “-” → −1
    Minus1,
}

fn next_charge_token(scanner: &mut Scanner) -> Option<ChargeToken> {
    match scanner.peek() {
        Some('+') => {
            scanner.pop();
            // try multi-digit or default
            if let Some(n) = lex_fifteen(scanner) {
                Some(ChargeToken::Signed(n))
            } else if scanner.peek() == Some('+') {
                scanner.pop();
                Some(ChargeToken::Plus2)
            } else {
                Some(ChargeToken::Plus1)
            }
        }
        Some('-') => {
            scanner.pop();
            if let Some(n) = lex_fifteen(scanner) {
                Some(ChargeToken::Signed(-n))
            } else if scanner.peek() == Some('-') {
                scanner.pop();
                Some(ChargeToken::Minus2)
            } else {
                Some(ChargeToken::Minus1)
            }
        }
        _ => None,
    }
}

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

/// Reads a charge. A charge of 0, as in `[C+0]`, is the same as no charge.
pub fn read_charge(scanner: &mut Scanner) -> Option<Charge> {
    let tok = next_charge_token(scanner)?;
    let raw = match tok {
        ChargeToken::Signed(n) => n,
        ChargeToken::Plus2 => 2,
        ChargeToken::Minus2 => -2,
        ChargeToken::Plus1 => 1,
        ChargeToken::Minus1 => -1,
    };
    (raw != 0).then(|| raw.try_into().expect("valid Charge"))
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
    fn sign_only() {
        for after in AFTER {
            check(&format!("+{after}"), 1, 1);
            check(&format!("-{after}"), -1, 1);
            check(&format!("++{after}"), 2, 2);
            check(&format!("--{after}"), -2, 2);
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
            // at most two signs, and only if they are the same
            ("+++", 2, 2),
            ("---", -2, 2),
            ("+-", 1, 1),
            ("-+", -1, 1),
            // either a number or a second sign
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
