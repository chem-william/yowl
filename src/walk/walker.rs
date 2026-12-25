use super::{Error, Follower};
use crate::{
    feature::BondKind,
    graph::{Atom, Bond, JoinPool},
};

/// Performs a full SMILES depth-first search (DFS) `graph` of atoms, emitting SMILES via [`Follower`].
///
/// The ring numbers of an atom come before its branches, as in `C1(C)CC1`.
///
/// # Errors
///
/// Returns an error if the bonds in `graph` are inconsistent, or if more than 100
/// rings would be open at the same time, as SMILES has no more ring numbers.
///
/// Also returns an error if the neighbors of an atom with a configuration other
/// than `@` or `@@` have to be reordered. This is not supported yet.
pub fn walk<F: Follower>(graph: Vec<Atom>, follower: &mut F) -> Result<(), Error> {
    let parents = find_parents(&graph)?;

    SmilesWalker {
        graph,
        parents,
        pool: JoinPool::new(),
        follower,
    }
    .traverse()
}

/// Finds the atom from which a depth-first search reaches each atom, or `None` if
/// the search starts there.
///
/// All bonds that are not between an atom and its parent close a ring.
fn find_parents(graph: &[Atom]) -> Result<Vec<Option<usize>>, Error> {
    let mut parents = vec![None; graph.len()];
    let mut visited = vec![false; graph.len()];
    // the last atom that had a bond to each atom, to find duplicates
    let mut last_source = vec![None; graph.len()];
    let mut stack = Vec::new();

    for root in 0..graph.len() {
        if visited[root] {
            continue;
        }
        stack.push((None, root));

        while let Some((parent, id)) = stack.pop() {
            if visited[id] {
                continue;
            }
            visited[id] = true;
            parents[id] = parent;

            for bond in graph[id].bonds.iter().rev() {
                validate_bond_indices(id, bond.tid, graph.len())?;
                if last_source[bond.tid].replace(id) == Some(id) {
                    return Err(Error::DuplicateBond(id, bond.tid));
                }
                stack.push((Some(id), bond.tid));
            }
        }
    }

    Ok(parents)
}

/// Encapsulates all global state for a SMILES traversal.
struct SmilesWalker<'a, F: Follower> {
    /// The atoms. Their bonds are taken out once they are visited.
    graph: Vec<Atom>,
    /// The atom from which each atom is reached.
    parents: Vec<Option<usize>>,
    /// Pool of ring‐closure trackers.
    pool: JoinPool,
    /// Sink for SMILES events.
    follower: &'a mut F,
}

impl<F: Follower> SmilesWalker<'_, F> {
    /// Iterate each root ID in order and write the atoms that are reached from it.
    fn traverse(&mut self) -> Result<(), Error> {
        for id in 0..self.graph.len() {
            if self.parents[id].is_none() {
                self.dfs_from_root(id)?;
            }
        }
        Ok(())
    }

    /// Handle one connected component starting at `root_id`.
    fn dfs_from_root(&mut self, root_id: usize) -> Result<(), Error> {
        // Prepare per-path state
        let mut stack = Vec::new();
        let mut chain = vec![root_id];

        self.visit(root_id, None, &mut stack)?;

        // Standard DFS loop
        while let Some((sid, bond)) = stack.pop() {
            backtrack_and_pop(sid, &mut chain, self.follower);
            self.visit(bond.tid, Some((sid, &bond)), &mut stack)?;
            chain.push(bond.tid);
        }
        Ok(())
    }

    /// Write an atom and its ring closures, and push the bonds to its children.
    ///
    /// `incoming` is the parent and its bond to this atom.
    fn visit(
        &mut self,
        id: usize,
        incoming: Option<(usize, &Bond)>,
        stack: &mut Vec<(usize, Bond)>,
    ) -> Result<(), Error> {
        let mut kind = self.graph[id].kind;
        let bonds = std::mem::take(&mut self.graph[id].bonds);

        let mut back_bond = None;
        let mut ring_bonds = Vec::new();
        let first_child = stack.len();

        // Neighbors are written in the order parent, ring closures, children. Count
        // how often two of them are swapped to get there, as it affects `@` and `@@`.
        let mut swaps = 0;
        for (idx, bond) in bonds.into_iter().enumerate() {
            if self.parents[id] == Some(bond.tid) {
                // A virtual hydrogen is in front of all neighbors except the parent.
                swaps += idx + usize::from(kind.has_virtual_hydrogen());
                back_bond = Some(bond);
            } else if self.parents[bond.tid] == Some(id) {
                stack.push((id, bond));
            } else {
                swaps += stack.len() - first_child;
                ring_bonds.push(bond);
            }
        }
        stack[first_child..].reverse();

        if !kind.swap_neighbors(swaps) {
            return Err(Error::UnsupportedConfiguration(id));
        }

        if let Some((sid, bond)) = incoming {
            let back_bond = back_bond.ok_or(Error::HalfBond(sid, id))?;
            check_bond_compatibility(bond, &back_bond)?;
            self.follower.extend(self.written_kind(sid, bond), kind);
        } else {
            self.follower.root(kind);
        }

        for bond in ring_bonds {
            let rnum = self.pool.hit(id, bond.tid);
            let rnum = rnum.ok_or(Error::Rnum(id, bond.tid))?;
            self.follower.join(self.written_kind(id, &bond), rnum);
        }

        Ok(())
    }

    /// Elide a single bond, unless it is between two aromatic atoms. An elided bond
    /// is aromatic there, so the `-` has to be written.
    fn written_kind(&self, sid: usize, bond: &Bond) -> BondKind {
        let both_aromatic = self.graph[sid].is_aromatic() && self.graph[bond.tid].is_aromatic();

        match bond.kind {
            BondKind::Single if !both_aromatic => BondKind::Elided,
            kind => kind,
        }
    }
}

/// Validate basic bond errors: unknown target or self-loop.
const fn validate_bond_indices(sid: usize, tid: usize, size: usize) -> Result<(), Error> {
    if tid >= size {
        Err(Error::UnknownTarget(sid, tid))
    } else if tid == sid {
        Err(Error::Loop(sid))
    } else {
        Ok(())
    }
}

/// Pop the chain back to `sid`, emitting branch closures as needed.
fn backtrack_and_pop<F: Follower>(sid: usize, chain: &mut Vec<usize>, follower: &mut F) {
    let mut to_pop = 0;
    while *chain.last().unwrap() != sid {
        chain.pop();
        to_pop += 1;
    }
    if to_pop > 0 {
        follower.pop(to_pop);
    }
}

/// Ensure the forward and back bonds match, respecting directionality.
fn check_bond_compatibility(fwd: &Bond, back: &Bond) -> Result<(), Error> {
    if fwd.is_directional() {
        if fwd.kind == back.kind.reverse() {
            Ok(())
        } else {
            Err(Error::IncompatibleBond(fwd.tid, back.tid))
        }
    } else if fwd.kind != back.kind {
        Err(Error::IncompatibleBond(fwd.tid, back.tid))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::Element;

    use super::*;
    use crate::feature::{AtomKind, BondKind, Symbol};
    use crate::graph::Bond;
    use crate::write::Writer;

    /// Simple linear C–O: should emit "CO"
    #[test]
    fn test_simple_linear() {
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![Bond::new(BondKind::Elided, 1)],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::O)),
                bonds: vec![Bond::new(BondKind::Elided, 0)],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "CO");
    }

    /// Two disconnected single atoms: C and O -> "C.O"
    #[test]
    fn test_disconnected_components() {
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::O)),
                bonds: vec![],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "C.O");
    }

    /// Four‐membered single‐bond ring: should emit "C1CCC1"
    #[test]
    fn test_four_member_ring() {
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 1),
                    Bond::new(BondKind::Single, 3),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 0),
                    Bond::new(BondKind::Single, 2),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 1),
                    Bond::new(BondKind::Single, 3),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 0),
                    Bond::new(BondKind::Single, 2),
                ],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "C1CCC1");
    }

    #[test]
    fn five_membered_ring_with_single_double_bond() {
        //      C
        //    /  \
        // 1 C    C
        //   \   /
        //    C=C
        //    0
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 1),
                    Bond::new(BondKind::Double, 4),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 0),
                    Bond::new(BondKind::Single, 2),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 1),
                    Bond::new(BondKind::Single, 3),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 2),
                    Bond::new(BondKind::Single, 4),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Double, 0),
                    Bond::new(BondKind::Single, 3),
                ],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "C=1CCCC=1");
    }

    #[test]
    fn five_membered_ring_with_two_double_bonds() {
        //      C
        //    /  \
        // 1 C    C
        //   \\  //
        //    C-C
        //    0
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Double, 1),
                    Bond::new(BondKind::Single, 4),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Double, 0),
                    Bond::new(BondKind::Single, 2),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 1),
                    Bond::new(BondKind::Single, 3),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Single, 2),
                    Bond::new(BondKind::Double, 4),
                ],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![
                    Bond::new(BondKind::Double, 3),
                    Bond::new(BondKind::Single, 0),
                ],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "C1=CCC=C1");
    }

    /// Directional bonds: up/down should emit "*/*"
    #[test]
    fn test_directional_bond() {
        let mut writer = Writer::default();
        let graph = vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Star),
                bonds: vec![Bond::new(BondKind::Up, 1)],
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Star),
                bonds: vec![Bond::new(BondKind::Down, 0)],
            },
        ];
        walk(graph, &mut writer).unwrap();
        assert_eq!(writer.write(), "*/*");
    }
}
