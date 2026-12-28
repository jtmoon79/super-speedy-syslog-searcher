# Performance plot information for gen-1000-3-foobar.log.lz4

- Hyperfine runs per data point: 5

- File: ./logs/other/tests/gen-1000-3-foobar.log.lz4
- Maximum file count: 300
- File Size: 37 KB (37442 bytes) (1 blocks), Uncompressed Size: 2262 KB (2315829 bytes) (36 blocks)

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

- RSS/Time measurements: 02:11:48
- BlockSz measurements: 00:00:22
- Total time: 02:12:12

## Max RSS by file count

[`performance-plot__gen-1000-3-foobar.log.lz4__300__rss.svg`](performance-plot__gen-1000-3-foobar.log.lz4__300__rss.svg)
[`performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 gen-1000-3-foobar.log.lz4 …`
- Max max RSS difference per 1 File: 51520 KB (×22.8 file size) (×805.0 Blocks)
- Avg max RSS difference per 1 File: 6278 KB (×2.8 file size) (×98.1 Blocks)
- Min max RSS difference per 1 File: -38480 KB (×-17.0 file size) (×-601.3 Blocks)

## Time by file count

[`performance-plot__gen-1000-3-foobar.log.lz4__300__time.svg`](performance-plot__gen-1000-3-foobar.log.lz4__300__time.svg)
[`performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.log.lz4__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 gen-1000-3-foobar.log.lz4 …`
- Time Difference per 1 File Max: 96 ms
- Time Difference per 1 File Avg: 30 ms
- Time Difference per 1 File Min: -33 ms

## Disk reads by file count

[``]()
[`performance-plot__gen-1000-3-foobar.log.lz4__300__diskio.md`](performance-plot__gen-1000-3-foobar.log.lz4__300__diskio.md)
[`performance-plot__gen-1000-3-foobar.log.lz4__300__diskio.csv`](performance-plot__gen-1000-3-foobar.log.lz4__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 gen-1000-3-foobar.log.lz4 …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 27 (×0.8 file blocks)
- Avg Read Count (syscr) per 1 File: 5 (×0.1 file blocks)
- Min Read Count (syscr) per 1 File: 5 (×0.1 file blocks)
- Max Read Bytes (rchar) per 1 File: 89566 (×0.0 file size) (×1.4 Blocks)
- Avg Read Bytes (rchar) per 1 File: 75183 (×0.0 file size) (×1.1 Blocks)
- Min Read Bytes (rchar) per 1 File: 74924 (×0.0 file size) (×1.1 Blocks)

## Time by block size

[`performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.svg`](performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.svg)
[`performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.md`](performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.md)
[`performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.csv`](performance-plot__gen-1000-3-foobar.log.lz4__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 gen-1000-3-foobar.log.lz4 …`
- Time Difference per 1 File Max: 96 ms
- Time Difference per 1 File Avg: 30 ms
- Time Difference per 1 File Min: -33 ms
