extern crate yowl;

use std::fs;

use yowl::feature::{AtomKind, BondKind, Symbol};
use yowl::graph::{Atom, Bond, Builder, Error};
use yowl::read::read;
use yowl::walk::walk;
use yowl::write::Writer;
use yowl::Element;

use pretty_assertions::assert_eq;

macro_rules! roundtrip_smiles {
    ($smiles:expr) => {{
        let mut writer = Writer::default();
        let _ = read($smiles, &mut writer, None);
        let written_smiles = writer.write();
        assert_eq!(written_smiles, $smiles);
    }};
}

#[test]
fn it_works() {
    let mut builder = Builder::default();
    read("CO", &mut builder, None).unwrap();

    assert_eq!(
        builder.build(),
        Ok(vec![
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::C)),
                bonds: vec![Bond::new(BondKind::Elided, 1)]
            },
            Atom {
                kind: AtomKind::Symbol(Symbol::Aliphatic(Element::O)),
                bonds: vec![Bond::new(BondKind::Elided, 0)]
            }
        ])
    );
}

#[test]
fn roundtripping_smiles_strings() {
    let all_smiles = [
        "CO",                                                                        // Simple molecule
        "C1=CC=CC=C1",                                                               // Benzene
        "C[C@H](O)[C@@H](O)C(=O)O",                                                  // Lactic acid
        "C1CC1C(=O)O", // Cyclopropanecarboxylic acid
        "[Db][Sg][Bh][Hs][Mt][Ds][Rg][Cn][Nh][Fl][Mc][Lv][Ts][Og]", // Novel elements
        "O=Cc1ccc(O)c(OC)c1COc1cc(C=O)ccc1O", // Vanilin
        "CC(=O)NCCC1=CNc2c1cc(OC)cc2CC(=O)NCCc1c[nH]c2ccc(OC)cc12", // Melatonin
        "CC1=C(C(=O)C[C@@H]1OC(=O)[C@@H]2[C@H](C2(C)C)/C=C(\\C)/C(=O)OC)C/C=C\\C=C", // Pyrethrin II
        "OC[C@@H](O1)[C@@H](O)[C@H](O)[C@@H]2[C@@H]1c3c(O)c(OC)c(O)cc3C(=O)O2", // Bergenin
        "CC(=O)OCCC(/C)=C\\C[C@H](C(C)=C)CCC=C", // a pheromone of the Californian scale insect
        "CC[C@H](O1)CC[C@@]12CCCO2", // (2S,2R)-Chalgogran
        "OCCc1c(C)[n+](cs1)Cc2cnc(C)nc2N", // Thiamine
        "[as]",        // Bracket aromatic As
        "[b]",         // Bracket aromatic B
        "[c]",         // Bracket aromatic C
        "[o]",         // Bracket aromatic O
        "[s]",         // Bracket aromatic S
        "[p]",         // Bracket aromatic P
        "c1ccc[se]1",  // Bracket aromatic Se
        "c1ccc[te]1",  // Bracket aromatic Te
        "[si]1cccc[si]1", // Bracket aromatic Si
        "[Db][Sg][Bh][Hs][Mt][Ds][Rg][Cn][Nh][Fl][Mc][Lv][Ts][Og]", // new names for new elements
        "C[Fe@TH](O)(Cl)F", // Unspecified TH stereochemistry
        "C[Fe@TB](O)(Cl)(Br)F", // Unspecified TB stereochemistry
        "C[Fe@SP](O)(Cl)F", // Unspecified SP stereochemistry
        "C5CCC(C14CCCC1C2CCCC23CCCC34)C5", // Bunch of rings
        "[13CH4]",     // Isotope
        "[13cH]1ccccc1", // Isotope on an aromatic atom
        "[1*]CC[2*]",  // Isotopes as labels of attachment points
        "[999CH4]",    // Isotope that doesn't exist
        "[CH3:1000][OH:9999]", // Atom maps with four digits
    ];

    for smiles in all_smiles {
        roundtrip_smiles!(smiles);
    }
}

// wikidata SMILES taken from https://github.com/hobofan/smiles-parser
// using the following query
//
// SELECT ?item ?itemLabel ?smiles
// WHERE
// {
//   ?item wdt:P31 wd:Q11173.
//   ?item wdt:P233 ?value.
//   ?item wdt:P233 ?smiles
//   SERVICE wikibase:label { bd:serviceParam wikibase:language "[AUTO_LANGUAGE],en". }
// }
// LIMIT 5000

#[test]
fn bunch_of_smiles() {
    let contents =
        fs::read_to_string("tests/parsed_smiles.smi").expect("'parse_smiles.smi' available");
    for smiles in contents.split_whitespace() {
        roundtrip_smiles!(smiles);
    }
}

#[test]
fn special_case_temp_iupac_names() {
    let mut writer = Writer::default();

    // old temporary IUPAC names names for new elements
    let smiles = "[Uun][Uuu][Uub][Uut][Uuq][Uup][Uuh][Uus][Uuo]";

    // new names for new elements
    let expected_smiles = "[Ds][Rg][Cn][Nh][Fl][Mc][Lv][Ts][Og]";

    let _ = read(smiles, &mut writer, None);
    let written_smiles = writer.write();
    assert_eq!(written_smiles, expected_smiles);
}

#[test]
fn invalid_stereochemistry() {
    let cases = [
        ("C/C(\\F)=C/F", 1),
        // one of the bonds also belongs to a neighboring stereo double bond
        ("F/C=C(/F)/C=C/C", 2),
    ];

    for (smiles, atom_idx) in cases {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        assert_eq!(builder.build(), Err(Error::Stereo(atom_idx)), "{smiles}");
    }
}

#[test]
fn unsupported_configuration_with_hydrogens() {
    let cases = [
        ("C[Pt@SP1H](F)Cl", 1),
        ("C[As@TB1H](F)(Cl)Br", 1),
        ("CC[Co@OH1H](F)(Cl)(Br)I", 2),
        ("C[C@AL1H]", 1),
        ("C[Fe@THH](Cl)F", 1),
    ];

    for (smiles, atom_idx) in cases {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        assert_eq!(
            builder.build(),
            Err(Error::UnsupportedConfiguration(atom_idx)),
            "{smiles}"
        );
    }

    // these don't need the configuration to be inverted
    for smiles in [
        "[Pt@SP1H](F)(Cl)C",
        "C[Pt@SP1](F)(Cl)Br",
        "C[Pt@SP1H0](F)(Cl)Br",
    ] {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        assert!(builder.build().is_ok(), "{smiles}");
    }
}

#[test]
fn valid_stereochemistry() {
    let smiles = "N/C(/O)=C(\\S)/F";
    let mut builder = Builder::default();
    read(smiles, &mut builder, None).unwrap();
    builder.build().expect("atoms");
}

#[test]
fn same_direction_bonds_of_different_double_bonds() {
    let all_smiles = [
        "O=C(/C=C/c1ccccc1)/C=C/c1ccccc1", // Dibenzylideneacetone
        "C/C=C/C(/C=C/C)/C=C/C",           // three double bonds around an sp3 carbon
        "C/C=C/N(/C=C/C)/C=C/C",           // three double bonds around a nitrogen
        "C/C(\\F)=CF",                     // directional bonds at only one end
        // the `/` bonds around the central double bond belong to the outer ones
        "C/C=C/C(C)=C(/C=C/C)/C=C/C",
    ];

    for smiles in all_smiles {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        assert!(builder.build().is_ok(), "{smiles}");
    }
}

#[test]
fn clockwise_smiles() {
    let smiles = "F[C@H](Cl)(Br)";
    let mut builder = Builder::default();
    read(smiles, &mut builder, None).unwrap();
    dbg!(&builder);
    builder.build().expect("atoms");
}

#[test]
fn counterclockwise_smiles() {
    let smiles = "F[C@@H](Cl)(Br)";
    let mut builder = Builder::default();
    read(smiles, &mut builder, None).unwrap();
    let atoms = builder.build().expect("atoms");
    let mut writer = Writer::default();
    dbg!(&atoms);
    let _ = walk(&atoms, &mut writer);
    dbg!(writer.write());
}

#[test]
fn numbered_configurations_are_written_as_read() {
    for (class, count) in [("SP", 3), ("TB", 20), ("OH", 30)] {
        for number in 1..=count {
            let smiles = format!("C[As@{class}{number}](F)(Cl)(Br)N");
            let mut writer = Writer::default();
            read(&smiles, &mut writer, None).unwrap();

            assert_eq!(writer.write(), smiles);
        }
    }
}

#[test]
fn graph_roundtrip_preserves_chirality() {
    // Expected strings were checked with RDKit to be the same stereoisomer as the input.
    // The ring closures make `walk` reach the stereocenters from a different neighbor than `read`.
    let cases = [
        // no hydrogen, reached from the last of four neighbors
        ("O1CC[C@](F)(Cl)C1", "O1C[C@@](CC1)(F)Cl"),
        ("O1CC[C@@](F)(Cl)C1", "O1C[C@](CC1)(F)Cl"),
        // no hydrogen, reached from the second neighbor
        ("O1CC[C@]1(F)Cl", "O1[C@@](CC1)(F)Cl"),
        // sulfoxide with an implicit lone pair
        ("O1CC[S@]1=O", "O1[S@@](CC1)=O"),
        // with hydrogen
        ("O1CC[C@H](F)C1", "O1C[C@H](CC1)F"),
        // not in a ring
        ("C[C@@](O)(F)Cl", "C[C@@](O)(F)Cl"),
        // testosterone
        (
            "C[C@]12CC[C@H]3[C@H]([C@@H]1CC[C@@H]2O)CCC4=CC(=O)CC[C@]34C",
            "C[C@]12[C@H]([C@H]3[C@H](CC2)[C@]4(CCC(C=C4CC3)=O)C)CC[C@@H]1O",
        ),
    ];

    for (smiles, expected) in cases {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        let atoms = builder.build().expect("atoms");
        let mut writer = Writer::default();
        walk(&atoms, &mut writer).expect("walk");

        assert_eq!(writer.write(), expected, "from {smiles}");
    }
}

#[test]
fn graph_roundtrip_keeps_single_bonds_between_aromatic_atoms() {
    // An elided bond between two aromatic atoms is aromatic, so `-` has to be written there.
    // Expected strings were checked with RDKit to be the same molecule as the input.
    let cases = [
        // biphenyl
        ("c1ccccc1-c1ccccc1", "c1c(cccc1)-c2ccccc2"),
        // carbazole, where the single bond is in a ring
        ("c1ccc2c(c1)-c1ccccc1N2", "c1cc-2c(cc1)Nc3ccccc-23"),
        // the single bond closes a ring
        ("c1-2ccccc1Nc1ccccc1-2", "c-12c(cccc2)Nc3c-1cccc3"),
        ("[nH]1cccc1-[nH0]1cccc1", "[nH]1c(ccc1)-[n]2cccc2"),
        // no `-` if one or both of the atoms are not aromatic
        ("C-c1ccccc1-C", "Cc1c(cccc1)C"),
        ("C-1-C-C1", "C1CC1"),
    ];

    for (smiles, expected) in cases {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        let atoms = builder.build().expect("atoms");
        let mut writer = Writer::default();
        walk(&atoms, &mut writer).expect("walk");

        assert_eq!(writer.write(), expected, "from {smiles}");
    }
}

#[test]
fn graph_roundtrip_with_many_rings() {
    // 100 rings that are all open at the same time, which is as many as there are ring numbers
    let digits: String = (0..100).map(|n| format!("C%{n:02}")).collect();

    for (smiles, num_rings) in [
        (digits.repeat(2), 100),
        // one ring after the other, which needs the numbers to be reused
        (format!("C{}", "(C1CC1)".repeat(1000)), 1000),
        ("C1CC1".repeat(300), 300),
    ] {
        let mut builder = Builder::default();
        read(&smiles, &mut builder, None).unwrap();
        let atoms = builder.build().expect("atoms");
        let num_atoms = atoms.len();
        let mut writer = Writer::default();
        walk(&atoms, &mut writer).expect("walk");

        let mut builder = Builder::default();
        read(&writer.write(), &mut builder, None).unwrap();
        let atoms = builder.build().expect("atoms");
        let num_bonds = atoms.iter().map(|atom| atom.bonds.len()).sum::<usize>() / 2;

        assert_eq!(atoms.len(), num_atoms);
        assert_eq!(num_bonds, num_atoms - 1 + num_rings);
    }
}

#[test]
fn ring_numbers_are_written_before_branches() {
    let all_smiles = [
        "C1CCCCC1",
        "CC1(CCC1)C",
        "C12(CCCCC1)CCCCC2",
        "C5CCC(C14CCCC1C2CCCC23CCCC34)C5",
        "OC[C@@H](O1)[C@@H](O)[C@H](O)[C@@H]2[C@@H]1c3c(O)c(OC)c(O)cc3C(=O)O2",
    ];

    for smiles in all_smiles {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        let mut writer = Writer::default();
        walk(&builder.build().expect("atoms"), &mut writer).expect("walk");
        let written = writer.write();

        let ring_after_branch = written.split(')').skip(1).any(|rest| {
            rest.trim_start_matches(['-', '=', '#', '$', ':', '/', '\\'])
                .starts_with(|c: char| c.is_ascii_digit() || c == '%')
        });
        assert!(!ring_after_branch, "{written} from {smiles}");
    }
}

#[test]
fn reordering_non_tetrahedral_configurations_is_unsupported() {
    // The ring closure makes `walk` reach the platinum from its last neighbor.
    let mut builder = Builder::default();
    read("N1CC[Pt@SP1](F)(Cl)N1", &mut builder, None).unwrap();
    assert_eq!(
        walk(&builder.build().expect("atoms"), &mut Writer::default()),
        Err(yowl::walk::Error::UnsupportedConfiguration(3))
    );

    // nothing is reordered here
    for smiles in ["C[Pt@SP1](F)(Cl)Br", "S[As@TB1](F)(Cl)(Br)N"] {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        let mut writer = Writer::default();
        walk(&builder.build().expect("atoms"), &mut writer).expect("walk");
        assert_eq!(writer.write(), smiles);
    }
}

#[test]
fn duplicate_bond() {
    let mut builder = Builder::default();
    read("C12CCCCC12", &mut builder, None).unwrap();
    assert_eq!(
        walk(&builder.build().expect("atoms"), &mut Writer::default()),
        Err(yowl::walk::Error::DuplicateBond(0, 5))
    );
}

#[test]
fn too_many_open_rings() {
    // every atom is bonded to all others
    let num_atoms = 25;
    let graph: Vec<_> = (0..num_atoms)
        .map(|sid| Atom {
            kind: AtomKind::Symbol(Symbol::Star),
            bonds: (0..num_atoms)
                .filter(|&tid| tid != sid)
                .map(|tid| Bond::new(BondKind::Elided, tid))
                .collect(),
        })
        .collect();

    assert!(matches!(
        walk(&graph, &mut Writer::default()),
        Err(yowl::walk::Error::Rnum(_, _))
    ));
}

#[test]
fn atom_bonded_to_itself() {
    let cases = [
        ("C11", 0),
        ("CC11", 1),
        ("C1CC122", 2),
        ("C=1-1", 0), // reported as a loop even though the bonds don't match
    ];

    for (smiles, atom_idx) in cases {
        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        assert_eq!(builder.build(), Err(Error::Loop(atom_idx)), "{smiles}");
    }

    // `1` is closed and then opened again, which is not a loop
    let mut builder = Builder::default();
    read("C1CC11CC1", &mut builder, None).unwrap();
    assert!(builder.build().is_ok());
}

#[test]
fn any_bonds() {
    // (input, written from the graph, implicit hydrogens of each atom)
    let cases = [
        ("C~C", "C~C", vec![4, 4]),
        ("C=C~C", "C=C~C", vec![2, 2, 4]),
        ("C(~O)C", "C(~O)C", vec![3, 2, 3]),
        ("N~[Fe]", "N~[Fe]", vec![3, 0]),
        ("c1ccccc1~C", "c1c(cccc1)~C", vec![1, 1, 1, 1, 1, 1, 4]),
        // The bond can be on either side of a ring closure
        ("C~1CC~1", "C1~CC1", vec![3, 2, 3]),
        ("C~1CC1", "C1~CC1", vec![3, 2, 3]),
        ("C1CC~1", "C1~CC1", vec![3, 2, 3]),
    ];

    for (smiles, expected, hydrogens) in cases {
        let mut writer = Writer::default();
        read(smiles, &mut writer, None).unwrap();
        assert_eq!(writer.write(), smiles);

        let mut builder = Builder::default();
        read(smiles, &mut builder, None).unwrap();
        let atoms = builder.build().expect("atoms");
        let counts: Vec<u8> = atoms.iter().map(Atom::suppressed_hydrogens).collect();
        assert_eq!(counts, hydrogens, "{smiles}");

        let mut writer = Writer::default();
        walk(&atoms, &mut writer).expect("walk");
        assert_eq!(writer.write(), expected, "{smiles}");
    }
}

#[test]
fn any_bond_does_not_match_other_ring_closure_bond() {
    let mut builder = Builder::default();
    read("C~1CC-1", &mut builder, None).unwrap();

    assert!(matches!(builder.build(), Err(Error::Join(..))));
}

#[test]
fn empty_smiles_has_no_atoms() {
    let mut builder = Builder::default();
    read("", &mut builder, None).unwrap();
    let atoms = builder.build().expect("atoms");
    assert!(atoms.is_empty());

    let mut writer = Writer::default();
    walk(&atoms, &mut writer).expect("walk");
    assert_eq!(writer.write(), "");
}

#[test]
fn smiles_with_single_quotes_are_ignored() {
    let mut writer = Writer::default();

    let smiles_with_quotes = "['Lv']['Ts']['Og']";
    let smiles_without_quotes = "[Lv][Ts][Og]";

    // Both variants should parse successfully and roundtrip as the one without quotes
    let _ = read(smiles_with_quotes, &mut writer, None);
    let written = writer.write();
    assert_eq!(written, smiles_without_quotes);

    let mut writer = Writer::default();
    let _ = read(smiles_without_quotes, &mut writer, None);
    let written2 = writer.write();
    assert_eq!(written2, smiles_without_quotes);
}

#[test]
fn error_reporting_with_quotes_matches_original_input() {
    use yowl::read::ReadError;
    let mut writer = Writer::default();
    // The error should be reported at the correct position in the original string,
    // even if there are single quotes before the error.
    let smiles = "C['Lv']['Ts']['Og']_";
    let err = read(smiles, &mut writer, None).unwrap_err();
    assert_eq!(err, ReadError::Character(19));
}
