## ETL

Input: `logs/programs/Event_Trace_Log/PITR/PointInTimeRestore.etl`

| Program      | Version      | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms) |
| ------------ | ------------ | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | --------------: |
| s4           | 0.11.86      | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    13.03 ± 0.99 |
| s4           | 0.11.86      | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    12.72 ± 0.52 |
| s4           | 0.11.86      | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    16.99 ± 1.12 |
| s4           | 0.11.86      | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    18.25 ± 1.24 |
| s4           | 0.11.86      | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |    14.64 ± 1.08 |
| s4           | 0.11.86      | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |    16.18 ± 0.84 |
| s4           | 0.11.86      | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |    16.67 ± 0.60 |
| s4           | 0.11.86      | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |    15.04 ± 0.84 |
| s4           | 0.11.86      | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |    16.53 ± 1.99 |
| s4           | 0.11.86      | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |    18.56 ± 3.92 |
| s4           | 0.11.86      | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.13 ± 0.50 |
| s4           | 0.11.86      | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.96 ± 0.88 |
| s4           | 0.11.86      | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    14.58 ± 0.91 |
| s4           | 0.11.86      | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    18.63 ± 0.79 |
| s4           | 0.11.86      | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    13.68 ± 0.48 |
| s4           | 0.11.86      | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |    17.47 ± 2.69 |
| s4           | 0.11.86      | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave                                             | 3         |    14.10 ± 1.42 |
| s4           | 0.11.86      | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,avx512bw,avx512cd,avx512dq,avx512f,avx512vl,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave | 3         |    12.31 ± 0.65 |
| tracerpt.exe | 10.0.26100.1 |                      |           | Windows                |                                                                                                                                                    |           |   111.27 ± 6.84 |
| Get-WinEvent | 7.6.11       |                      |           | pwsh                   |                                                                                                                                                    |           |  427.21 ± 10.83 |

CPU Model: AMD Ryzen 7 9700X 8-Core Processor

CPU Cores: 16

Operating System: Windows 11 Pro

Get-WinEvent timings include PowerShell startup.
