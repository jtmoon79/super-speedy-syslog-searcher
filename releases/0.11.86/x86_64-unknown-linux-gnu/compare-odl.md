## ODL

Input: `logs/programs/OneDrive/Local/Microsoft/OneDrive/logs/Personal/SyncEngine-2025-12-21.1217.11144.2.odl`

| Program                | Version    | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms)   |
| ---------------------- | ---------- | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | ----------------: |
| s4                     | 0.11.86    | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |      21.91 ± 1.07 |
| s4                     | 0.11.86    | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |      21.29 ± 0.98 |
| s4                     | 0.11.86    | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |      40.80 ± 2.55 |
| s4                     | 0.11.86    | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |      41.88 ± 3.08 |
| s4                     | 0.11.86    | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |      25.49 ± 3.47 |
| s4                     | 0.11.86    | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |      24.50 ± 1.52 |
| s4                     | 0.11.86    | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |      23.16 ± 1.14 |
| s4                     | 0.11.86    | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |      22.50 ± 1.28 |
| s4                     | 0.11.86    | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |      21.75 ± 0.42 |
| s4                     | 0.11.86    | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |      21.03 ± 0.98 |
| s4                     | 0.11.86    | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |      20.95 ± 0.64 |
| s4                     | 0.11.86    | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |      20.84 ± 0.52 |
| s4                     | 0.11.86    | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |     25.97 ± 15.85 |
| s4                     | 0.11.86    | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |      38.00 ± 1.07 |
| s4                     | 0.11.86    | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |      22.25 ± 0.87 |
| s4                     | 0.11.86    | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |      21.46 ± 0.50 |
| s4                     | 0.11.86    | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave                                             | 3         |      20.50 ± 0.44 |
| s4                     | 0.11.86    | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,avx512bw,avx512cd,avx512dq,avx512f,avx512vl,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave | 3         |      20.67 ± 0.69 |
| odl.py                 | 2.0        |                      |           | Python 3.13.14         |                                                                                                                                                    | 2         |     239.34 ± 6.64 |
| OneDriveExplorer (CLI) | 2026.12.08 |                      |           | standalone             |                                                                                                                                                    |           | 10086.03 ± 227.34 |

CPU Model: AMD Ryzen 7 9700X 8-Core Processor

CPU Cores: 16

Operating System: Windows 11 Pro

OneDriveExplorer uses its standalone CLI with ODL process parallelism disabled; the readers may decode different numbers of messages.
