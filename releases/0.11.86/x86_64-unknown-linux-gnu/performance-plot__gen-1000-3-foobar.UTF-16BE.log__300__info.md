# Performance plot information for gen-1000-3-foobar.UTF-16BE.log

- Hyperfine runs per data point: 5

- File: ./logs/other/tests/gen-1000-3-foobar.UTF-16BE.log
- Maximum file count: 300
- File Size: 3068 KB (3140994 bytes) (48 blocks)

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

- RSS/Time measurements: 02:29:14
- BlockSz measurements: 00:00:25
- Total time: 02:29:40

## Max RSS by file count

[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss.svg`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss.svg)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 gen-1000-3-foobar.UTF-16BE.log …`
- Max max RSS difference per 1 File: 1168 KB (×0.4 file size) (×18.3 Blocks)
- Avg max RSS difference per 1 File: 631 KB (×0.2 file size) (×9.9 Blocks)
- Min max RSS difference per 1 File: -60 KB (×-0.0 file size) (×-0.9 Blocks)

## Time by file count

[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__time.svg`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__time.svg)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.md`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.md)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.csv`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 gen-1000-3-foobar.UTF-16BE.log …`
- Time Difference per 1 File Max: 355 ms
- Time Difference per 1 File Avg: 35 ms
- Time Difference per 1 File Min: -235 ms

## Disk reads by file count

[``]()
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__diskio.md`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__diskio.md)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__diskio.csv`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 gen-1000-3-foobar.UTF-16BE.log …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 71 (×1.5 file blocks)
- Avg Read Count (syscr) per 1 File: 48 (×1.0 file blocks)
- Min Read Count (syscr) per 1 File: 48 (×1.0 file blocks)
- Max Read Bytes (rchar) per 1 File: 3155685 (×1.0 file size) (×48.2 Blocks)
- Avg Read Bytes (rchar) per 1 File: 3141301 (×1.0 file size) (×47.9 Blocks)
- Min Read Bytes (rchar) per 1 File: 3141042 (×1.0 file size) (×47.9 Blocks)

## Time by block size

[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.svg`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.svg)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.md`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.md)
[`performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.csv`](performance-plot__gen-1000-3-foobar.UTF-16BE.log__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 gen-1000-3-foobar.UTF-16BE.log …`
- Time Difference per 1 File Max: 355 ms
- Time Difference per 1 File Avg: 35 ms
- Time Difference per 1 File Min: -235 ms
