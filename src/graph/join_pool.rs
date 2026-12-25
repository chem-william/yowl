use crate::feature::Rnum;
use std::collections::{HashMap, VecDeque};

/// Hands out ring numbers.
///
/// Every ring gets a new number, as OpenSMILES recommends. Once they have all
/// been used, the numbers of closed rings are used again.
pub struct JoinPool {
    /// Numbers that are not in use, next one first.
    free: VecDeque<Rnum>,
    /// Numbers of the open rings.
    open: HashMap<(usize, usize), Rnum>,
}

impl JoinPool {
    pub fn new() -> Self {
        Self {
            // 0 is valid too, but it's unusual, so it goes last
            free: (1..=99).chain([0]).map(Rnum::new).collect(),
            open: HashMap::new(),
        }
    }

    /// Opens a ring between `sid` and `tid`, or closes it if it's already open.
    ///
    /// Returns `None` if all ring numbers belong to open rings.
    pub fn hit(&mut self, sid: usize, tid: usize) -> Option<Rnum> {
        // Sort the pair so (1,4) == (4,1)
        let key = if sid < tid { (sid, tid) } else { (tid, sid) };

        if let Some(rnum) = self.open.remove(&key) {
            self.free.push_back(rnum);
            return Some(rnum);
        }

        let rnum = self.free.pop_front()?;
        self.open.insert(key, rnum);
        Some(rnum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn same_number_for_both_ends() {
        let mut pool = JoinPool::new();

        assert_eq!(pool.hit(1, 4), Some(Rnum::new(1)));
        assert_eq!(pool.hit(4, 1), Some(Rnum::new(1)));
    }

    #[test]
    fn closed_numbers_are_only_reused_when_the_others_run_out() {
        let mut pool = JoinPool::new();

        for n in (1..=99).chain([0]) {
            assert_eq!(pool.hit(0, 1), Some(Rnum::new(n)));
            assert_eq!(pool.hit(0, 1), Some(Rnum::new(n)));
        }

        assert_eq!(pool.hit(0, 1), Some(Rnum::new(1)));
    }

    #[test]
    fn no_number_left() {
        let mut pool = JoinPool::new();

        for tid in 1..=100 {
            assert!(pool.hit(0, tid).is_some());
        }
        assert_eq!(pool.hit(0, 101), None);

        // closing one makes its number available again
        assert_eq!(pool.hit(0, 7), Some(Rnum::new(7)));
        assert_eq!(pool.hit(0, 101), Some(Rnum::new(7)));
    }
}
