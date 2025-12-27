# Serde Cow<'a, str> vs String Performance Comparison

I saw an article [serde's borrowing can be treacherous](https://yossarian.net/til/post/serde-s-borrowing-can-be-treacherous/) and I was curious about the performance impact of using `Cow<'a, str>` instead of `String` as I have always used `String` in my code because it is very convenient. The article suggested using `Cow<'a, str>` as a potential solution to avoid unnecessary allocations. While it may seem like it makes perfect sense to not allocate when possible, this benchmark aims to evaluate whether using `Cow<'a, str>` actually provides a performance benefit over using `String` directly.

## Benchmark Setup

The benchmark is run using the `criterion` crate. The benchmark is run with the following parameters:

- `NUM_OBJECTS`: 1,000,000
- `STRING_SIZE`: 200

JSON is generated using the following methods:

- `generate_happy_path_json`: Generates a JSON array of objects with simple strings (happy path. no escaping needed)
- `generate_partial_escaped_json`: Generates a JSON array where some objects have escaped strings
- `generate_pathological_json`: Generates a JSON array where all objects have escaped strings (pathological case)

### Machine 

- CPU: AMD Ryzen 7 5800X3D @ 4.5GHz
- RAM: 32GB DDR4 3200MHz
- Storage: WD_BLACK SN850X 1TB NVMe SSD
- Kernel: 6.17.9-arch1-1

## Raw Results

```
Gnuplot not found, using plotters backend
Benchmarking happy_path/owned_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 14.3s, or reduce sample count to 30.
happy_path/owned_string time:   [144.07 ms 144.19 ms 144.30 ms]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) low mild
Benchmarking happy_path/cow_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 49.9s, or reduce sample count to 10.
happy_path/cow_string   time:   [97.999 ms 98.089 ms 98.178 ms]
Found 19 outliers among 100 measurements (19.00%)
  6 (6.00%) low severe
  10 (10.00%) low mild
  1 (1.00%) high mild
  2 (2.00%) high severe
Benchmarking happy_path/zero_copy_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 51.8s, or reduce sample count to 10.
happy_path/zero_copy_string
                        time:   [96.199 ms 96.261 ms 96.315 ms]
Found 6 outliers among 100 measurements (6.00%)
  3 (3.00%) low severe
  3 (3.00%) low mild

Benchmarking partial_escaped/owned_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 16.2s, or reduce sample count to 30.
partial_escaped/owned_string
                        time:   [163.01 ms 163.16 ms 163.30 ms]
Found 8 outliers among 100 measurements (8.00%)
  2 (2.00%) low severe
  5 (5.00%) low mild
  1 (1.00%) high severe
Benchmarking partial_escaped/cow_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 57.8s, or reduce sample count to 10.
partial_escaped/cow_string
                        time:   [135.03 ms 135.15 ms 135.27 ms]
Found 10 outliers among 100 measurements (10.00%)
  2 (2.00%) low severe
  1 (1.00%) low mild
  6 (6.00%) high mild
  1 (1.00%) high severe

Benchmarking pathological/owned_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 18.1s, or reduce sample count to 20.
pathological/owned_string
                        time:   [180.97 ms 181.08 ms 181.18 ms]
Found 7 outliers among 100 measurements (7.00%)
  1 (1.00%) low severe
  6 (6.00%) low mild
Benchmarking pathological/cow_string: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 62.9s, or reduce sample count to 10.
pathological/cow_string time:   [182.37 ms 182.55 ms 182.75 ms]
Found 6 outliers among 100 measurements (6.00%)
  1 (1.00%) low mild
  5 (5.00%) high severe
```

## Formatted Results

### Happy Path (No Escaping Needed)

| Implementation | Lower Bound | Estimate | Upper Bound | vs String |
|----------------|-------------|----------|-------------|-----------|
| `String` | 144.07 ms | 144.19 ms | 144.30 ms | baseline |
| `Cow<'a, str>` | 97.999 ms | 98.089 ms | 98.178 ms | **38.0561% faster** |
| `&'a str` | 96.199 ms | 96.261 ms | 96.315 ms | **39.8659% faster** |

### Partial Escaped (Some Objects Need Escaping)

| Implementation | Lower Bound | Estimate | Upper Bound | vs String |
|----------------|-------------|----------|-------------|-----------|
| `String` | 163.01 ms | 163.16 ms | 163.30 ms | baseline |
| `Cow<'a, str>` | 135.03 ms | 135.15 ms | 135.27 ms | **18.7791% faster** |

### Pathological Case (All Objects Need Escaping)

| Implementation | Lower Bound | Estimate | Upper Bound | vs String |
|----------------|-------------|----------|-------------|-----------|
| `String` | 180.97 ms | 181.08 ms | 181.18 ms | baseline |
| `Cow<'a, str>` | 182.37 ms | 182.55 ms | 182.75 ms | **0.808% slower** |

