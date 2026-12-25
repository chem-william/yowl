use thiserror::Error;

#[derive(Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("join error")]
    Join(usize, usize),
    #[error("rnum error")]
    Rnum(usize),
    #[error("conflicting directional bonds at atom {0}")]
    Stereo(usize),
    #[error("configuration of atom {0} is not supported together with hydrogens")]
    UnsupportedConfiguration(usize),
    #[error("atom {0} is bonded to itself")]
    Loop(usize),
}
