use std::fmt::{Display, Write};

use crate::feature::{AtomKind, BondKind, Rnum};
use crate::walk::Follower;

/// A `Follower` that builds a string SMILEs representation.
///
/// ```
/// use yowl::walk::Follower;
/// use yowl::write::Writer;
/// use yowl::feature::{AtomKind, BondKind, Symbol};
///
/// let mut writer = Writer::default();
///
/// writer.root(AtomKind::Symbol(Symbol::Star));
/// writer.extend(BondKind::Double, AtomKind::Symbol(Symbol::Star));
///
/// assert_eq!(writer.write(), "*=*")
/// ```
#[derive(Debug, PartialEq, Eq, Default)]
pub struct Writer {
    output: String,
    /// Where each atom on the current path starts in `output`.
    starts: Vec<usize>,
}

impl Writer {
    #[must_use]
    pub fn write(self) -> String {
        self.output
    }

    fn push(&mut self, part: impl Display) {
        write!(self.output, "{part}").expect("write to string");
    }
}

impl Follower for Writer {
    fn root(&mut self, root: AtomKind) {
        self.starts.push(self.output.len());
        if self.starts.len() > 1 {
            self.output.push('.');
        }
        self.push(root);
    }

    fn extend(&mut self, bond_kind: BondKind, atom_kind: AtomKind) {
        self.starts.push(self.output.len());
        self.push(bond_kind);
        self.push(atom_kind);
    }

    fn join(&mut self, bond_kind: BondKind, rnum: Rnum) {
        assert!(!self.starts.is_empty(), "no atom to join");

        self.push(bond_kind);
        self.push(rnum);
    }

    fn pop(&mut self, depth: usize) {
        assert!(depth < self.starts.len(), "overpop");

        let branch = self.starts.split_off(self.starts.len() - depth);
        if let Some(&start) = branch.first() {
            self.output.insert(start, '(');
            self.output.push(')');
        }
    }
}

#[cfg(test)]
mod write {
    use crate::feature::Symbol;

    use super::*;
    use crate::Element;
    use pretty_assertions::assert_eq;

    #[test]
    fn p1() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));

        assert_eq!(writer.write(), "*")
    }

    #[test]
    fn p2() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Single, AtomKind::Symbol(Symbol::Star));

        assert_eq!(writer.write(), "*-*")
    }

    #[test]
    fn p1_p1() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.root(AtomKind::Symbol(Symbol::Star));

        assert_eq!(writer.write(), "*.*")
    }

    #[test]
    fn p3() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Single, AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Single, AtomKind::Symbol(Symbol::Star));

        assert_eq!(writer.write(), "*-*-*")
    }

    #[test]
    fn p3_branched() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.extend(
            BondKind::Elided,
            AtomKind::Symbol(Symbol::Aliphatic(Element::F)),
        );
        writer.pop(1);
        writer.extend(
            BondKind::Elided,
            AtomKind::Symbol(Symbol::Aliphatic(Element::Cl)),
        );

        assert_eq!(writer.write(), "*(F)Cl")
    }

    #[test]
    fn c3() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.join(BondKind::Single, Rnum::new(1));
        writer.extend(BondKind::Single, AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Double, AtomKind::Symbol(Symbol::Star));
        writer.join(BondKind::Single, Rnum::new(1));

        assert_eq!(writer.write(), "*-1-*=*-1")
    }

    #[test]
    fn c3_branched() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Elided, AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Elided, AtomKind::Symbol(Symbol::Star));
        writer.join(BondKind::Elided, Rnum::new(1));
        writer.pop(2);
        writer.join(BondKind::Elided, Rnum::new(1));

        assert_eq!(writer.write(), "*(**1)1")
    }

    #[test]
    fn nested_branch() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Elided, AtomKind::Symbol(Symbol::Star));
        writer.extend(BondKind::Single, AtomKind::Symbol(Symbol::Star));
        writer.pop(1);
        writer.extend(BondKind::Elided, AtomKind::Symbol(Symbol::Star));
        writer.pop(2);
        writer.extend(BondKind::Double, AtomKind::Symbol(Symbol::Star));

        assert_eq!(writer.write(), "*(*(-*)*)=*")
    }

    #[test]
    fn pop_nothing() {
        let mut writer = Writer::default();

        writer.root(AtomKind::Symbol(Symbol::Star));
        writer.pop(0);

        assert_eq!(writer.write(), "*")
    }
}
