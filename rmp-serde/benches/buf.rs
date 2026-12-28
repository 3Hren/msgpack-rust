#![feature(test)]

extern crate test;

use serde::{Deserialize, Serialize};

use test::Bencher;

#[bench]
fn bench_ignored_fields(bencher: &mut Bencher) {
    #[derive(Serialize)]
    struct Entry<'a> {
        name: &'a str,
        bounds: (u64, u64),
    }
    let entries: Vec<_> = (0..1000).map(|i| Entry {
        name: "abcdefghijklmnopqrstuvwxyz",
        bounds: (i, i + 1000),
    }).collect();
    let buf = rmp_serde::to_vec_named(&(entries, 42u8)).unwrap();
    bencher.iter(|| rmp_serde::from_slice::<(serde::de::IgnoredAny, u8)>(&buf).unwrap());
}

#[bench]
fn bench_strings_1000(bencher: &mut Bencher) {
    bench_strings(bencher, 1000);
}

#[bench]
fn bench_strings_5000(bencher: &mut Bencher) {
    bench_strings(bencher, 5000);
}

#[bench]
fn bench_strings_10000(bencher: &mut Bencher) {
    bench_strings(bencher, 10000);
}

fn bench_strings(bencher: &mut Bencher, size: usize) {
    let vec: Vec<String> = std::iter::repeat_n("abcdefghijklmnopqrstuvwxyz".into(), size).collect();

    let mut buf = Vec::new();
    vec.serialize(&mut rmp_serde::Serializer::new(&mut buf)).unwrap();

    bencher.iter(|| {
        <Vec<String>>::deserialize(&mut rmp_serde::Deserializer::new(&buf[..])).unwrap();
    });
}
