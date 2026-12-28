# Performance plot information for gen-1000-3-foobar.log.xz

- Hyperfine runs per data point: 5

- File: ./logs/other/tests/gen-1000-3-foobar.log.xz
- Maximum file count: 300
- File Size: 20 KB (19544 bytes) (1 blocks), Uncompressed Size: 2262 KB (2315829 bytes) (36 blocks)

- Build profile: release
- Version: 0.11.86
- Commit: 4a8f95caf4163dbdee46f109a5bf175cc91a80af
- Tag: 0.11.86
- MSRV: 1.99.1
- Allocator: system
- Platform: x86_64-unknown-linux-gnu
- Optimization level: 3
- Run on: Ubuntu 24.04
- CPU: AMD Ryzen 7 9700X 8-Core Processor (16 cores)
- RAM: 46981 MB

## Run durations

- RSS/Time measurements: 02:26:30
- BlockSz measurements: 00:00:23
- Total time: 02:26:54

## Max RSS by file count

[`performance-plot__gen-1000-3-foobar.log.xz__300__rss.svg`](performance-plot__gen-1000-3-foobar.log.xz__300__rss.svg)
[`performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 gen-1000-3-foobar.log.xz …`
- Max max RSS difference per 1 File: 3804 KB (×1.7 file size) (×59.4 Blocks)
- Avg max RSS difference per 1 File: 3183 KB (×1.4 file size) (×49.7 Blocks)
- Min max RSS difference per 1 File: 2500 KB (×1.1 file size) (×39.1 Blocks)

## Time by file count

[`performance-plot__gen-1000-3-foobar.log.xz__300__time.svg`](performance-plot__gen-1000-3-foobar.log.xz__300__time.svg)
[`performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.log.xz__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 gen-1000-3-foobar.log.xz …`
- Time Difference per 1 File Max: 8334 ms
- Time Difference per 1 File Avg: 33 ms
- Time Difference per 1 File Min: -8931 ms

## Disk reads by file count

[``]()
[`performance-plot__gen-1000-3-foobar.log.xz__300__diskio.md`](performance-plot__gen-1000-3-foobar.log.xz__300__diskio.md)
[`performance-plot__gen-1000-3-foobar.log.xz__300__diskio.csv`](performance-plot__gen-1000-3-foobar.log.xz__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 gen-1000-3-foobar.log.xz …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 46 (×1.3 file blocks)
- Avg Read Count (syscr) per 1 File: 24 (×0.7 file blocks)
- Min Read Count (syscr) per 1 File: 24 (×0.7 file blocks)
- Max Read Bytes (rchar) per 1 File: 34289 (×0.0 file size) (×0.5 Blocks)
- Avg Read Bytes (rchar) per 1 File: 19906 (×0.0 file size) (×0.3 Blocks)
- Min Read Bytes (rchar) per 1 File: 19647 (×0.0 file size) (×0.3 Blocks)

## Time by block size

[`performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.svg`](performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.svg)
[`performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.md`](performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.md)
[`performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.csv`](performance-plot__gen-1000-3-foobar.log.xz__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 gen-1000-3-foobar.log.xz …`
- Time Difference per 1 File Max: 8334 ms
- Time Difference per 1 File Avg: 33 ms
- Time Difference per 1 File Min: -8931 ms
