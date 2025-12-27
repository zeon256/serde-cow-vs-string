use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::Deserialize;
use std::{borrow::Cow, hint::black_box};

#[derive(Deserialize)]
struct OwnedString {
    pub a: u32,
    pub b: f64,
    pub c: String,
}

#[derive(Deserialize)]
struct CowString<'a> {
    pub a: u32,
    pub b: f64,
    #[serde(borrow)]
    pub c: Cow<'a, str>,
}

#[derive(Deserialize)]
struct ZeroCopyString<'a> {
    pub a: u32,
    pub b: f64,
    pub c: &'a str,
}

/// Generate a JSON array of objects with simple strings (happy path - no escaping needed)
fn generate_happy_path_json(num_objects: usize, string_size: usize) -> String {
    let objects = (0..num_objects)
        .map(|i| {
            let simple_string = "x".repeat(string_size);
            format!(
                r#"{{"a": {}, "b": {:.2}, "c": "{}"}}"#,
                i,
                i as f64 * 3.14,
                simple_string
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", objects.join(","))
}

/// Generate a JSON array where some objects have escaped strings
/// Uses a seeded RNG (seed 67) to randomly determine which objects need escaping
fn generate_partial_escaped_json(num_objects: usize, string_size: usize) -> String {
    let mut rng = StdRng::seed_from_u64(67);
    let objects = (0..num_objects)
        .map(|i| {
            let string_content = if rng.random_bool(0.5) {
                // Happy path - no escaping
                "x".repeat(string_size)
            } else {
                // Needs escaping - contains escaped sequences in JSON
                let mut s = "x".repeat(string_size);
                if string_size > 10 {
                    // Insert JSON escape sequences at various positions
                    s.replace_range(string_size / 4..string_size / 4 + 2, "\\n");
                    s.replace_range(string_size / 2..string_size / 2 + 2, "\\\"");
                    s.replace_range(3 * string_size / 4..3 * string_size / 4 + 2, "\\\\");
                }
                s
            };
            format!(
                r#"{{"a": {}, "b": {:.2}, "c": "{}"}}"#,
                i,
                i as f64 * 3.14,
                string_content
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", objects.join(","))
}

/// Generate a JSON array where all objects have escaped strings (pathological case)
fn generate_pathological_json(num_objects: usize, string_size: usize) -> String {
    let objects = (0..num_objects)
        .map(|i| {
            let mut escaped_string = "x".repeat(string_size);
            if string_size > 10 {
                // Insert JSON escape sequences at various positions
                escaped_string.replace_range(string_size / 4..string_size / 4 + 2, "\\n");
                escaped_string.replace_range(string_size / 2..string_size / 2 + 2, "\\\"");
                escaped_string.replace_range(3 * string_size / 4..3 * string_size / 4 + 2, "\\\\");
                escaped_string.replace_range(string_size / 8..string_size / 8 + 2, "\\t");
            }
            format!(
                r#"{{"a": {}, "b": {:.2}, "c": "{}"}}"#,
                i,
                i as f64 * 3.14,
                escaped_string
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", objects.join(","))
}

pub fn criterion_benchmark(c: &mut Criterion) {
    const NUM_OBJECTS: usize = 1_000_000;
    const STRING_SIZE: usize = 200;

    // Ahppy  (No escaping needed)
    let mut group = c.benchmark_group("happy_path");

    group.bench_function("owned_string", |b| {
        let json = generate_happy_path_json(NUM_OBJECTS, STRING_SIZE);
        b.iter(|| {
            let result = serde_json::from_str::<Vec<OwnedString>>(black_box(&json)).unwrap();
            black_box(result);
        });
    });

    group.bench_function("cow_string", |b| {
        b.iter_batched(
            || generate_happy_path_json(NUM_OBJECTS, STRING_SIZE),
            |json| {
                let result = serde_json::from_str::<Vec<CowString>>(black_box(&json)).unwrap();
                black_box(result);
            },
            BatchSize::SmallInput,
        );
    });

    group.bench_function("zero_copy_string", |b| {
        b.iter_batched(
            || generate_happy_path_json(NUM_OBJECTS, STRING_SIZE),
            |json| {
                let result = serde_json::from_str::<Vec<ZeroCopyString>>(black_box(&json)).unwrap();
                black_box(result);
            },
            BatchSize::SmallInput,
        );
    });

    group.finish();

    // Partial escaping (Some objects need escaping)
    let mut group = c.benchmark_group("partial_escaped");

    group.bench_function("owned_string", |b| {
        let json = generate_partial_escaped_json(NUM_OBJECTS, STRING_SIZE);
        b.iter(|| {
            let result = serde_json::from_str::<Vec<OwnedString>>(black_box(&json)).unwrap();
            black_box(result);
        });
    });

    group.bench_function("cow_string", |b| {
        b.iter_batched(
            || generate_partial_escaped_json(NUM_OBJECTS, STRING_SIZE),
            |json| {
                let result = serde_json::from_str::<Vec<CowString>>(black_box(&json)).unwrap();
                black_box(result);
            },
            BatchSize::SmallInput,
        );
    });

    group.finish();

    // Pathological case (All objects need escaping)
    let mut group = c.benchmark_group("pathological");

    group.bench_function("owned_string", |b| {
        let json = generate_pathological_json(NUM_OBJECTS, STRING_SIZE);
        b.iter(|| {
            let result = serde_json::from_str::<Vec<OwnedString>>(black_box(&json)).unwrap();
            black_box(result);
        });
    });

    group.bench_function("cow_string", |b| {
        b.iter_batched(
            || generate_pathological_json(NUM_OBJECTS, STRING_SIZE),
            |json| {
                let result = serde_json::from_str::<Vec<CowString>>(black_box(&json)).unwrap();
                black_box(result);
            },
            BatchSize::SmallInput,
        );
    });

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
