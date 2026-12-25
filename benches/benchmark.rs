use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use yowl::graph::{Atom, Builder};
use yowl::read::read;
use yowl::walk::walk;
use yowl::write::Writer;

const SMILES_STRINGS: [&str; 13] = [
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
    "[CH2:1]=[CH:2][CH:3]=[CH:4][CH2:5][H:6]", // To benchmark mapping
];

fn benchmark_smiles_parsing(c: &mut Criterion) {
    c.bench_function("parse_smiles", |b| {
        b.iter(|| {
            for smiles in &SMILES_STRINGS {
                let mut builder = Builder::default();
                read(smiles, &mut builder, None).unwrap();
            }
        });
    });
}

fn build_graphs() -> Vec<Vec<Atom>> {
    SMILES_STRINGS
        .iter()
        .map(|smiles| {
            let mut builder = Builder::default();
            read(smiles, &mut builder, None).unwrap();
            builder.build().unwrap()
        })
        .collect()
}

fn benchmark_smiles_writing(c: &mut Criterion) {
    c.bench_function("write_smiles", |b| {
        // `walk` consumes the graph, so every iteration needs new ones
        b.iter_batched(
            build_graphs,
            |graphs| {
                for graph in graphs {
                    let mut writer = Writer::default();
                    walk(graph, &mut writer).unwrap();
                    black_box(writer.write());
                }
            },
            BatchSize::SmallInput,
        );
    });
}

criterion_group!(benches, benchmark_smiles_parsing, benchmark_smiles_writing);
criterion_main!(benches);
