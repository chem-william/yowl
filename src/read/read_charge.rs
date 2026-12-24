use std::convert::TryInto;

use super::scanner::Scanner;
use crate::feature::Charge;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChargeToken {
    /// +n or -n, where n ∈ 1..=15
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

fn lex_fifteen(scanner: &mut Scanner) -> Option<i8> {
    match scanner.peek() {
        Some('1'..='9') => {
            // first digit
            let c = scanner.pop().unwrap();
            let v = i8::try_from(c.to_digit(10).unwrap()).expect("first digit charge as i8");
            // if that digit was ‘1’, check for 0–5
            if v == 1 {
                if let Some('0'..='5') = scanner.peek() {
                    let c2 = scanner.pop().unwrap();
                    return Some(
                        i8::try_from(c2.to_digit(10).unwrap()).expect("second charge digit as i8")
                            + 10,
                    );
                }
            }
            Some(v)
        }
        _ => None,
    }
}

pub fn read_charge(scanner: &mut Scanner) -> Option<Charge> {
    let tok = next_charge_token(scanner)?;
    let raw = match tok {
        ChargeToken::Signed(n) => n,
        ChargeToken::Plus2 => 2,
        ChargeToken::Minus2 => -2,
        ChargeToken::Plus1 => 1,
        ChargeToken::Minus1 => -1,
    };
    Some(raw.try_into().expect("valid Charge"))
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
            // a number doesn't start with a zero
            ("+0", 1, 1),
            ("-0", -1, 1),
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
