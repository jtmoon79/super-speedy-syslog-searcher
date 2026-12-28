# Performance plot information for Microsoft-Windows-Kernel-PnP__Configuration.evtx

- Hyperfine runs per data point: 5

- File: ./logs/programs/evtx/Microsoft-Windows-Kernel-PnP__Configuration.evtx
- Maximum file count: 300
- File Size: 1029 KB (1052672 bytes) (17 blocks)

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

- RSS/Time measurements: 00:27:21
- BlockSz measurements: 00:00:06
- Total time: 00:27:28

## Max RSS by file count

[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss.svg`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss.svg)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.md`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.md)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.csv`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.csv)

- Plot: Max RSS (KB) per N file
- Command: `./target/release/s4 Microsoft-Windows-Kernel-PnP__Configuration.evtx …`
- Max max RSS difference per 1 File: 8076 KB (×7.8 file size) (×126.2 Blocks)
- Avg max RSS difference per 1 File: 919 KB (×0.9 file size) (×14.4 Blocks)
- Min max RSS difference per 1 File: -5656 KB (×-5.5 file size) (×-88.4 Blocks)

## Time by file count

[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__time.svg`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__time.svg)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.md`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.md)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.csv`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__rss_time_data.csv)

- Plot: Time (ms) mean per N file
- Command: `./target/release/s4 Microsoft-Windows-Kernel-PnP__Configuration.evtx …`
- Time Difference per 1 File Max: 136 ms
- Time Difference per 1 File Avg: 5 ms
- Time Difference per 1 File Min: -106 ms

## Disk reads by file count

[``]()
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__diskio.md`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__diskio.md)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__diskio.csv`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__300__diskio.csv)

- Plot: Disk reads (syscr, rchar) per N file
- Maximum file count: 300
- Command: `./target/release/s4 Microsoft-Windows-Kernel-PnP__Configuration.evtx …`
- Disk I/O from `/proc/<pid>/io` (one run per file count)
- Page cache: dropped when permitted (at least one fnum)
- Max Read Count (syscr) per 1 File: 111 (×6.5 file blocks)
- Avg Read Count (syscr) per 1 File: 82 (×4.8 file blocks)
- Min Read Count (syscr) per 1 File: 82 (×4.8 file blocks)
- Max Read Bytes (rchar) per 1 File: 1075597 (×1.0 file size) (×16.4 Blocks)
- Avg Read Bytes (rchar) per 1 File: 1061172 (×1.0 file size) (×16.2 Blocks)
- Min Read Bytes (rchar) per 1 File: 1060913 (×1.0 file size) (×16.2 Blocks)

## Time by block size

[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.svg`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.svg)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.md`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.md)
[`performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.csv`](performance-plot__Microsoft-Windows-Kernel-PnP__Configuration.evtx__blocksz_8192.csv)

- Plot: Time (ms) mean per 8192 BlockSz step for 10 runs
- Command: `65535 ./target/release/s4 Microsoft-Windows-Kernel-PnP__Configuration.evtx …`
- Time Difference per 1 File Max: 136 ms
- Time Difference per 1 File Avg: 5 ms
- Time Difference per 1 File Min: -106 ms
