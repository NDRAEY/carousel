use carousel::ecs::{
    World,
    storage::{hash::HashEntityStorage, nohash::NoHashEntityStorage},
};
use divan::Bencher;
use std::hint::black_box;

const SIZES: [usize; 5] = [1024, 2048, 4096, 8192, 16384];

fn filled_hash_world(n: usize) -> World<HashEntityStorage> {
    let mut world = World::new(HashEntityStorage::new());
    for _ in 0..n {
        let _ = world.entity().with(()).spawn();
    }
    world
}

fn filled_nohash_world(n: usize) -> World<NoHashEntityStorage> {
    let mut world = World::new(NoHashEntityStorage::new());
    for _ in 0..n {
        let _ = world.entity().with(()).spawn();
    }
    world
}

#[divan::bench(args = SIZES)]
fn spawn_hash(bencher: Bencher, n: usize) {
    bencher
        .with_inputs(|| World::new(HashEntityStorage::new()))
        .bench_local_values(|mut world| {
            for _ in 0..n {
                black_box(world.entity().with(()).spawn());
            }
            world
        });
}

#[divan::bench(args = SIZES)]
fn spawn_nohash(bencher: Bencher, n: usize) {
    bencher
        .with_inputs(|| World::new(NoHashEntityStorage::new()))
        .bench_local_values(|mut world| {
            for _ in 0..n {
                black_box(world.entity().with(()).spawn());
            }
            world
        });
}

#[divan::bench(args = SIZES)]
fn query_hash(bencher: Bencher, n: usize) {
    bencher
        .with_inputs(|| filled_hash_world(n))
        .bench_local_refs(|world| {
            black_box(world.query().with::<()>().perform());
        });
}

#[divan::bench(args = SIZES)]
fn query_nohash(bencher: Bencher, n: usize) {
    bencher
        .with_inputs(|| filled_nohash_world(n))
        .bench_local_refs(|world| {
            black_box(world.query().with::<()>().perform());
        });
}

fn main() {
    divan::main();
}
