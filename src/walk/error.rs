use thiserror::Error;

/// An error resulting from depth-first traversal of a graph
/// representation.
#[derive(Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("A bond is missing its counterpart: ({0}, {1})")]
    HalfBond(usize, usize),
    #[error("A bond is duplicated: ({0}, {1})")]
    DuplicateBond(usize, usize),
    #[error("The target of a bond is unknown: ({0}, {1})")]
    UnknownTarget(usize, usize),
    #[error("A bond is incompatible: ({0}, {1})")]
    IncompatibleBond(usize, usize),
    #[error("A loop was detected at node: {0}")]
    Loop(usize),
    #[error("Too many rings are open at once to write the bond: ({0}, {1})")]
    Rnum(usize, usize),
    #[error("The configuration of atom {0} is not supported if its neighbors are reordered")]
    UnsupportedConfiguration(usize),
}
