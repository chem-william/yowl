use crate::Element;

use super::{error::ReadError, missing_character::missing_character, scanner::Scanner};
use crate::feature::{AtomKind, Symbol};

/// Reads an atom that can be written without brackets, such as `c` or `Cl`.
pub fn read_organic(scanner: &mut Scanner) -> Result<Option<AtomKind>, ReadError> {
    let symbol = match scanner.peek() {
        Some('*') => Symbol::Star,

        Some('b') => Symbol::Aromatic(Element::B),
        Some('c') => Symbol::Aromatic(Element::C),
        Some('n') => Symbol::Aromatic(Element::N),
        Some('o') => Symbol::Aromatic(Element::O),
        Some('p') => Symbol::Aromatic(Element::P),
        Some('s') => Symbol::Aromatic(Element::S),

        Some('N') => Symbol::Aliphatic(Element::N),
        Some('O') => Symbol::Aliphatic(Element::O),
        Some('P') => Symbol::Aliphatic(Element::P),
        Some('S') => Symbol::Aliphatic(Element::S),
        Some('F') => Symbol::Aliphatic(Element::F),
        Some('I') => Symbol::Aliphatic(Element::I),

        // these may have a second letter
        Some(first @ ('A' | 'B' | 'C' | 'T')) => {
            scanner.pop();
            let element = match (first, scanner.peek()) {
                ('A', Some('t')) => Element::At,
                ('B', Some('r')) => Element::Br,
                ('C', Some('l')) => Element::Cl,
                ('T', Some('s')) => Element::Ts,
                ('B', _) => return Ok(Some(AtomKind::Symbol(Symbol::Aliphatic(Element::B)))),
                ('C', _) => return Ok(Some(AtomKind::Symbol(Symbol::Aliphatic(Element::C)))),
                _ => return Err(missing_character(scanner)),
            };
            Symbol::Aliphatic(element)
        }

        _ => return Ok(None),
    };
    scanner.pop();

    Ok(Some(AtomKind::Symbol(symbol)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn b_x() {
        let mut scanner = Scanner::new("Bx");
        let atom = read_organic(&mut scanner);

        assert_eq!(
            atom,
            Ok(Some(AtomKind::Symbol(Symbol::Aliphatic(Element::B))))
        )
    }

    #[test]
    fn c_x() {
        let mut scanner = Scanner::new("Cx");
        let atom = read_organic(&mut scanner);

        assert_eq!(
            atom,
            Ok(Some(AtomKind::Symbol(Symbol::Aliphatic(Element::C))))
        )
    }

    #[test]
    fn scan_aromatics() {
        let aromatic_strings = ["b", "c", "n", "o", "p", "s"];
        let aromatic_results = [
            Element::B,
            Element::C,
            Element::N,
            Element::O,
            Element::P,
            Element::S,
        ];
        for (inp, out) in aromatic_strings.iter().zip(aromatic_results) {
            let mut scanner = Scanner::new(inp);
            let atom = read_organic(&mut scanner);

            assert_eq!(atom, Ok(Some(AtomKind::Symbol(Symbol::Aromatic(out)))))
        }
    }

    #[test]
    fn chlorine() {
        let mut scanner = Scanner::new("Cl");
        let atom = read_organic(&mut scanner);

        assert_eq!(
            atom,
            Ok(Some(AtomKind::Symbol(Symbol::Aliphatic(Element::Cl))))
        )
    }
}
