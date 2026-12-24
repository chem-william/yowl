use std::fmt;

use crate::{Element, Isotope};

use super::{Charge, Configuration, VirtualHydrogen};
use crate::feature::element_ext::ElementExt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Symbol {
    Star,
    Aliphatic(Element),
    Aromatic(Element),
}

/// Minimal context-sensitive representation of an atom kind.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AtomKind {
    Symbol(Symbol),
    Bracket {
        isotope: Option<Isotope>,
        symbol: Symbol,
        configuration: Option<Configuration>,
        hcount: Option<VirtualHydrogen>,
        charge: Option<Charge>,
        map: Option<u16>,
    },
}

impl AtomKind {
    /// Returns true if the kind was defined as being aromatic.
    #[must_use]
    pub const fn is_aromatic(&self) -> bool {
        match self {
            Self::Symbol(Symbol::Aromatic(_)) => true,
            Self::Symbol(Symbol::Aliphatic(_) | Symbol::Star) => false,
            Self::Bracket { symbol, .. } => match symbol {
                Symbol::Aromatic(_) => true,
                Symbol::Aliphatic(_) | Symbol::Star => false,
            },
        }
    }

    /// Returns the valence targets for this atom kind.
    #[must_use]
    pub fn targets(&self) -> &[u8] {
        match self {
            Self::Symbol(Symbol::Star) => &[],
            Self::Symbol(Symbol::Aliphatic(aliphatic)) => aliphatic.targets(),
            Self::Symbol(Symbol::Aromatic(aromatic)) => aromatic.targets(),
            Self::Bracket { symbol, charge, .. } => match symbol {
                Symbol::Star => &[],
                Symbol::Aromatic(element) | Symbol::Aliphatic(element) => {
                    elemental_targets(*element, *charge)
                }
            },
        }
    }

    /// Inverts configuration given if it and at least one implicit
    /// hydrogen are present.
    ///
    /// # Panics
    ///
    /// Panics given a Configuration other than TH1 or TH2.
    pub fn invert_configuration(&mut self) {
        if !self.try_invert_configuration() {
            unimplemented!("TODO: handle inversion for non-TH");
        }
    }

    /// Does what [`Self::invert_configuration`] does, but returns false and
    /// leaves the configuration as it is where that one panics.
    pub(crate) fn try_invert_configuration(&mut self) -> bool {
        let Self::Bracket {
            hcount: Some(hcount),
            configuration: Some(configuration),
            ..
        } = self
        else {
            return true;
        };

        if hcount.is_zero() {
            return true;
        }

        *configuration = match configuration {
            Configuration::TH1 => Configuration::TH2,
            Configuration::TH2 => Configuration::TH1,
            _ => return false,
        };

        true
    }

    /// Keeps the chirality intact when the neighbor at `idx` is written first.
    ///
    /// `@` and `@@` depend on the order of the neighbors, so they swap each time
    /// the neighbor moves past another one. A virtual hydrogen sits in front of
    /// the rest and counts as one more.
    ///
    /// # Panics
    ///
    /// Panics if an atom with a virtual hydrogen needs a swap but isn't TH1 or TH2.
    pub(crate) fn adjust_configuration(&mut self, idx: usize) {
        let Self::Bracket {
            hcount,
            configuration: Some(configuration),
            ..
        } = self
        else {
            return;
        };

        let has_hydrogen = hcount.is_some_and(|hcount| !hcount.is_zero());
        let moves = idx + usize::from(has_hydrogen);
        if moves % 2 == 1 {
            *configuration = match *configuration {
                Configuration::TH1 => Configuration::TH2,
                Configuration::TH2 => Configuration::TH1,
                _ if has_hydrogen => unimplemented!("TODO: handle inversion for non-TH"),
                other => other,
            };
        }
    }
}

pub const fn elemental_targets(element: Element, charge: Option<Charge>) -> &'static [u8] {
    match element {
        Element::B => match charge {
            Some(Charge { value: -3 }) => &OXYGEN_TARGET,
            Some(Charge { value: -2 }) => &NITROGEN_TARGET,
            Some(Charge { value: -1 }) => &CARBON_TARGET,
            None => &BORON_TARGET,
            _ => &EMPTY_TARGET,
        },
        Element::C | Element::Si => match charge {
            Some(Charge { value: -2 }) => &OXYGEN_TARGET,
            Some(Charge { value: -1 }) => &NITROGEN_TARGET,
            Some(Charge { value: 1 }) => &BORON_TARGET,
            None => &CARBON_TARGET,
            _ => &EMPTY_TARGET,
        },
        Element::N | Element::P | Element::As => match charge {
            Some(Charge { value: 1 }) => &CARBON_TARGET,
            Some(Charge { value: -1 }) => &SULFUR_TARGET,
            None => &NITROGEN_TARGET,
            _ => &EMPTY_TARGET,
        },
        Element::O => match charge {
            Some(Charge { value: 1 }) => &NITROGEN_TARGET,
            None => &OXYGEN_TARGET,
            _ => &EMPTY_TARGET,
        },
        Element::S | Element::Se | Element::Te => match charge {
            Some(Charge { value: 1 }) => &NITROGEN_TARGET,
            None => &SULFUR_TARGET,
            _ => &EMPTY_TARGET,
        },
        Element::F | Element::Cl | Element::Br | Element::I | Element::At | Element::Ts => {
            match charge {
                None => &HALOGEN_TARGET,
                _ => &EMPTY_TARGET,
            }
        }
        _ => &EMPTY_TARGET,
    }
}

const BORON_TARGET: [u8; 1] = [3];
const HALOGEN_TARGET: [u8; 1] = [1];
const CARBON_TARGET: [u8; 1] = [4];
const NITROGEN_TARGET: [u8; 2] = [3, 5];
const OXYGEN_TARGET: [u8; 1] = [2];
const SULFUR_TARGET: [u8; 3] = [2, 4, 6];
const EMPTY_TARGET: [u8; 0] = [];

impl fmt::Display for AtomKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Symbol(Symbol::Star) => write!(f, "*"),
            Self::Symbol(Symbol::Aliphatic(element)) => write!(f, "{}", element.symbol()),
            Self::Symbol(Symbol::Aromatic(element)) => {
                write!(f, "{}", element.symbol().to_lowercase())
            }
            Self::Bracket {
                isotope,
                symbol,
                hcount,
                configuration,
                charge,
                map,
            } => {
                write!(f, "[")?;

                if let Some(isotope) = isotope {
                    write!(f, "{}", isotope.mass_number())?;
                }

                match symbol {
                    Symbol::Star => write!(f, "*")?,
                    Symbol::Aliphatic(element) => write!(f, "{}", element.symbol())?,
                    Symbol::Aromatic(element) => write!(f, "{}", element.symbol().to_lowercase())?,
                }

                if let Some(configuration) = configuration {
                    write!(f, "{configuration}")?;
                }

                if let Some(hcount) = hcount {
                    write!(f, "{hcount}")?;
                }

                if let Some(charge) = charge {
                    write!(f, "{charge}")?;
                }

                if let Some(map) = map {
                    write!(f, ":{map}")?;
                }

                write!(f, "]")
            }
        }
    }
}

#[cfg(test)]
mod invert {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn aliphatic_organic() {
        let mut kind = AtomKind::Symbol(Symbol::Aliphatic(Element::C));

        kind.invert_configuration();

        match kind {
            AtomKind::Symbol(Symbol::Aliphatic(_)) => (),
            _ => panic!("expected aliphatic"),
        }
    }

    #[test]
    fn th1_h_none() {
        let mut kind = AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(Configuration::TH1),
            hcount: None,
            charge: None,
            map: None,
        };

        kind.invert_configuration();

        match kind {
            AtomKind::Bracket { configuration, .. } => {
                assert_eq!(configuration, Some(Configuration::TH1))
            }
            _ => panic!("expected bracket"),
        }
    }

    #[test]
    fn th1_h1() {
        let mut kind = AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(Configuration::TH1),
            hcount: Some(VirtualHydrogen::H1),
            charge: None,
            map: None,
        };

        kind.invert_configuration();

        match kind {
            AtomKind::Bracket { configuration, .. } => {
                assert_eq!(configuration, Some(Configuration::TH2))
            }
            _ => panic!("expected bracket"),
        }
    }

    #[test]
    fn th2_h1() {
        let mut kind = AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(Configuration::TH2),
            hcount: Some(VirtualHydrogen::H1),
            charge: None,
            map: None,
        };

        kind.invert_configuration();

        match kind {
            AtomKind::Bracket { configuration, .. } => {
                assert_eq!(configuration, Some(Configuration::TH1))
            }
            _ => panic!("expected bracket"),
        }
    }

    #[test]
    fn sp1_h1() {
        let mut kind = AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(Configuration::SP1),
            hcount: Some(VirtualHydrogen::H1),
            charge: None,
            map: None,
        };
        let before = kind;

        assert!(!kind.try_invert_configuration());
        assert_eq!(kind, before);
    }

    #[test]
    fn sp1_h_none() {
        let mut kind = AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(Configuration::SP1),
            hcount: None,
            charge: None,
            map: None,
        };
        let before = kind;

        assert!(kind.try_invert_configuration());
        assert_eq!(kind, before);
    }

    #[test]
    fn adjust_configuration() {
        use Configuration::{TH1, TH2};

        let bracket = |configuration, hcount| AtomKind::Bracket {
            isotope: None,
            symbol: Symbol::Star,
            configuration: Some(configuration),
            hcount,
            charge: None,
            map: None,
        };
        // the configuration expected when the neighbor at index 0, 1, 2, ... is written first
        let cases = [
            (None, [TH1, TH2, TH1, TH2]),
            (Some(VirtualHydrogen::H0), [TH1, TH2, TH1, TH2]),
            (Some(VirtualHydrogen::H1), [TH2, TH1, TH2, TH1]),
        ];

        for (hcount, expected) in cases {
            for (idx, expected) in expected.into_iter().enumerate() {
                let mut kind = bracket(TH1, hcount);

                kind.adjust_configuration(idx);

                assert_eq!(kind, bracket(expected, hcount), "{hcount:?}, index {idx}");
            }
        }
    }

    #[test]
    fn is_aromatic_unbracketed() {
        assert!(!AtomKind::Symbol(Symbol::Star).is_aromatic());
        assert!(!AtomKind::Symbol(Symbol::Aliphatic(Element::N)).is_aromatic());
        assert!(AtomKind::Symbol(Symbol::Aromatic(Element::N)).is_aromatic());
    }

    #[test]
    fn display_simple_kinds() {
        assert_eq!(AtomKind::Symbol(Symbol::Star).to_string(), "*");
        assert_eq!(
            AtomKind::Symbol(Symbol::Aliphatic(Element::Br)).to_string(),
            "Br"
        );
        assert_eq!(
            AtomKind::Symbol(Symbol::Aromatic(Element::S)).to_string(),
            "s"
        );
    }

    #[test]
    fn targets_star_and_alph_and_arom() {
        let empty: &[u8] = &[];
        assert_eq!(AtomKind::Symbol(Symbol::Star).targets(), empty);
        assert_eq!(
            AtomKind::Symbol(Symbol::Aliphatic(Element::S)).targets(),
            &[2, 4, 6]
        );
        assert_eq!(
            AtomKind::Symbol(Symbol::Aromatic(Element::P)).targets(),
            &[3, 5]
        );
    }
}
