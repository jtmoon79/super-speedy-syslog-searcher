# Performance plot information for Xorg.0.log

- Hyperfine runs per data point: 5

- File: ./logs/NetBSD9.3/Xorg.0.log
- Maximum file count: 300
- File Size: 39 KB (39124 bytes) (1 blocks)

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

- RSS/Time measurements: 00:22:05
- BlockSz measurements: 00:00:06
- Total time: 00:22:12

## Max RSS by file count

[`performance-plot__Xorg.0.log__300__rss.svg`](performance-plot__Xorg.0.log__300__rss.svg)
[`performance-plot__Xorg.0.log__300__rss_time_data.md`](performance-plot__Xorg.0.log__300__rss_time_data.md)
[`performance-plot__Xorg.0.log__300__rss_time_data.csv`](performance-plot__Xorg.0.log__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 Xorg.0.log …`
- Max max RSS difference per 1 File: 992 KB (×25.4 file size) (×15.5 Blocks)
- Avg max RSS difference per 1 File: 339 KB (×8.7 file size) (×5.3 Blocks)
- Min max RSS difference per 1 File: -256 KB (×-6.6 file size) (×-4.0 Blocks)

## Time by file count

[`performance-plot__Xorg.0.log__300__time.svg`](performance-plot__Xorg.0.log__300__time.svg)
[`performance-plot__Xorg.0.log__300__rss_time_data.md`](performance-plot__Xorg.0.log__300__rss_time_data.md)
[`performance-plot__Xorg.0.log__300__rss_time_data.csv`](performance-plot__Xorg.0.log__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 Xorg.0.log …`
- Time Difference per 1 File Max: 51 ms
- Time Difference per 1 File Avg: 4 ms
- Time Difference per 1 File Min: -71 ms

## Disk reads by file count

[``]()
[`performance-plot__Xorg.0.log__300__diskio.md`](performance-plot__Xorg.0.log__300__diskio.md)
[`performance-plot__Xorg.0.log__300__diskio.csv`](performance-plot__Xorg.0.log__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 Xorg.0.log …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 23 (×23.0 file blocks)
- Avg Read Count (syscr) per 1 File: 1 (×1.0 file blocks)
- Min Read Count (syscr) per 1 File: 1 (×1.0 file blocks)
- Max Read Bytes (rchar) per 1 File: 53814 (×1.4 file size) (×0.8 Blocks)
- Avg Read Bytes (rchar) per 1 File: 39431 (×1.0 file size) (×0.6 Blocks)
- Min Read Bytes (rchar) per 1 File: 39172 (×1.0 file size) (×0.6 Blocks)

## Time by block size

[`performance-plot__Xorg.0.log__blocksz_8192.svg`](performance-plot__Xorg.0.log__blocksz_8192.svg)
[`performance-plot__Xorg.0.log__blocksz_8192.md`](performance-plot__Xorg.0.log__blocksz_8192.md)
[`performance-plot__Xorg.0.log__blocksz_8192.csv`](performance-plot__Xorg.0.log__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 Xorg.0.log …`
- Time Difference per 1 File Max: 51 ms
- Time Difference per 1 File Avg: 4 ms
- Time Difference per 1 File Min: -71 ms
