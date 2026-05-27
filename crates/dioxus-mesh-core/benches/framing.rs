//! Benchmarks for mesh frame encoding and decoding.

#![allow(missing_docs)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use dioxus_mesh_core::frame::{decode_frame, encode_frame};

fn framing(c: &mut Criterion) {
    let payload = vec![42_u8; 16 * 1024];
    let frame = encode_frame(&payload);

    c.bench_function("encode_16k_frame", |b| {
        b.iter(|| encode_frame(black_box(&payload)));
    });

    c.bench_function("decode_16k_frame", |b| {
        b.iter(|| decode_frame(black_box(&frame)).unwrap());
    });
}

criterion_group!(benches, framing);
criterion_main!(benches);
