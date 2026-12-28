# Performance plot information for utmp

- Hyperfine runs per data point: 5

- File: ./logs/OpenBSD7.4/x86_64/utmp
- Maximum file count: 300
- File Size: 7 KB (6992 bytes) (1 blocks)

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

- RSS/Time measurements: 00:01:43
- BlockSz measurements: 00:00:02
- Total time: 00:01:46

## Max RSS by file count

[`performance-plot__utmp__300__rss.svg`](performance-plot__utmp__300__rss.svg)
[`performance-plot__utmp__300__rss_time_data.md`](performance-plot__utmp__300__rss_time_data.md)
[`performance-plot__utmp__300__rss_time_data.csv`](performance-plot__utmp__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 utmp …`
- Max max RSS difference per 1 File: 440 KB (×62.9 file size) (×6.9 Blocks)
- Avg max RSS difference per 1 File: 36 KB (×5.1 file size) (×0.6 Blocks)
- Min max RSS difference per 1 File: -372 KB (×-53.1 file size) (×-5.8 Blocks)

## Time by file count

[`performance-plot__utmp__300__time.svg`](performance-plot__utmp__300__time.svg)
[`performance-plot__utmp__300__rss_time_data.md`](performance-plot__utmp__300__rss_time_data.md)
[`performance-plot__utmp__300__rss_time_data.csv`](performance-plot__utmp__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 utmp …`
- Time Difference per 1 File Max: 2 ms
- Time Difference per 1 File Avg: 0 ms
- Time Difference per 1 File Min: -1 ms

## Disk reads by file count

[``]()
[`performance-plot__utmp__300__diskio.md`](performance-plot__utmp__300__diskio.md)
[`performance-plot__utmp__300__diskio.csv`](performance-plot__utmp__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 utmp …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 23 (×23.0 file blocks)
- Avg Read Count (syscr) per 1 File: 1 (×1.0 file blocks)
- Min Read Count (syscr) per 1 File: 1 (×1.0 file blocks)
- Max Read Bytes (rchar) per 1 File: 21682 (×3.1 file size) (×0.3 Blocks)
- Avg Read Bytes (rchar) per 1 File: 7299 (×1.0 file size) (×0.1 Blocks)
- Min Read Bytes (rchar) per 1 File: 7040 (×1.0 file size) (×0.1 Blocks)

## Time by block size

[`performance-plot__utmp__blocksz_8192.svg`](performance-plot__utmp__blocksz_8192.svg)
[`performance-plot__utmp__blocksz_8192.md`](performance-plot__utmp__blocksz_8192.md)
[`performance-plot__utmp__blocksz_8192.csv`](performance-plot__utmp__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 utmp …`
- Time Difference per 1 File Max: 2 ms
- Time Difference per 1 File Avg: 0 ms
- Time Difference per 1 File Min: -1 ms
