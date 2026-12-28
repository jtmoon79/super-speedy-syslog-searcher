# Performance plot information for log-collect.logarchive

- Hyperfine runs per data point: 5

- File: ./logs/programs/AppleUnifiedLogs/log-collect.logarchive
- Maximum file count: 30
- File Size: 5 KB (4096 bytes) (1 blocks)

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

- RSS/Time measurements: 00:29:52
- BlockSz measurements: 00:08:42
- Total time: 00:38:35

## Max RSS by file count

[`performance-plot__log-collect.logarchive__30__rss.svg`](performance-plot__log-collect.logarchive__30__rss.svg)
[`performance-plot__log-collect.logarchive__30__rss_time_data.md`](performance-plot__log-collect.logarchive__30__rss_time_data.md)
[`performance-plot__log-collect.logarchive__30__rss_time_data.csv`](performance-plot__log-collect.logarchive__30__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 log-collect.logarchive …`
- Max max RSS difference per 1 File: 1177540 KB (×235508.0 file size) (×18399.3 Blocks)
- Avg max RSS difference per 1 File: 300195 KB (×60039.0 file size) (×4690.6 Blocks)
- Min max RSS difference per 1 File: -1036964 KB (×-207392.8 file size) (×-16202.8 Blocks)

## Time by file count

[`performance-plot__log-collect.logarchive__30__time.svg`](performance-plot__log-collect.logarchive__30__time.svg)
[`performance-plot__log-collect.logarchive__30__rss_time_data.md`](performance-plot__log-collect.logarchive__30__rss_time_data.md)
[`performance-plot__log-collect.logarchive__30__rss_time_data.csv`](performance-plot__log-collect.logarchive__30__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 log-collect.logarchive …`
- Time Difference per 1 File Max: 975 ms
- Time Difference per 1 File Avg: 677 ms
- Time Difference per 1 File Min: 467 ms

## Disk reads by file count

[``]()
[`performance-plot__log-collect.logarchive__30__diskio.md`](performance-plot__log-collect.logarchive__30__diskio.md)
[`performance-plot__log-collect.logarchive__30__diskio.csv`](performance-plot__log-collect.logarchive__30__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 30
- Command: `./target/release/s4 log-collect.logarchive …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 964 (×964.0 file blocks)
- Avg Read Count (syscr) per 1 File: 937 (×937.0 file blocks)
- Min Read Count (syscr) per 1 File: 935 (×935.0 file blocks)
- Max Read Bytes (rchar) per 1 File: 202093572 (×49339.3 file size) (×3083.8 Blocks)
- Avg Read Bytes (rchar) per 1 File: 202080799 (×49336.1 file size) (×3083.6 Blocks)
- Min Read Bytes (rchar) per 1 File: 202079329 (×49335.8 file size) (×3083.5 Blocks)

## Time by block size

[`performance-plot__log-collect.logarchive__blocksz_8192.svg`](performance-plot__log-collect.logarchive__blocksz_8192.svg)
[`performance-plot__log-collect.logarchive__blocksz_8192.md`](performance-plot__log-collect.logarchive__blocksz_8192.md)
[`performance-plot__log-collect.logarchive__blocksz_8192.csv`](performance-plot__log-collect.logarchive__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 log-collect.logarchive …`
- Time Difference per 1 File Max: 975 ms
- Time Difference per 1 File Avg: 677 ms
- Time Difference per 1 File Min: 467 ms
