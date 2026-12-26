## EVTX

Input: `logs/programs/evtx/Microsoft-Windows-Kernel-PnP__Configuration.evtx`

| Program          | Version   | Profile              | Allocator | Platform               | CPU Features                                                                                                                                       | Opt Level | Wall Clock (ms) |
| ---------------- | --------- | -------------------- | --------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | --------------: |
| s4               | 0.11.86   | mimalloc             | mimalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    11.31 ± 0.48 |
| s4               | 0.11.86   | release              | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    10.31 ± 0.74 |
| s4               | 0.11.86   | release_O0_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.41 ± 0.44 |
| s4               | 0.11.86   | release_O0_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.96 ± 0.48 |
| s4               | 0.11.86   | release_O1_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |     9.34 ± 0.39 |
| s4               | 0.11.86   | release_O1_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |     9.84 ± 0.31 |
| s4               | 0.11.86   | release_O1_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 1         |    10.30 ± 0.48 |
| s4               | 0.11.86   | release_O2_cgu1      | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.75 ± 0.28 |
| s4               | 0.11.86   | release_O2_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.65 ± 0.77 |
| s4               | 0.11.86   | release_O2_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 2         |     9.53 ± 0.40 |
| s4               | 0.11.86   | release_O3_cgu1_pa   | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |     8.95 ± 0.27 |
| s4               | 0.11.86   | release_O3_cgu256_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |     9.29 ± 0.37 |
| s4               | 0.11.86   | release_O3_cgu512_pa | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |     8.79 ± 0.22 |
| s4               | 0.11.86   | release_Opt0         | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 0         |    13.11 ± 0.64 |
| s4               | 0.11.86   | rpmalloc             | rpmalloc  | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,sse,sse2,sse3                                                                                                                      | 3         |    10.51 ± 0.65 |
| s4               | 0.11.86   | x86_64-msvc-v2       | system    | x86_64-pc-windows-msvc | cmpxchg16b,fxsr,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3                                                                                           | 3         |     9.31 ± 0.55 |
| s4               | 0.11.86   | x86_64-msvc-v3       | system    | x86_64-pc-windows-msvc | avx,avx2,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave                                             | 3         |     9.31 ± 0.51 |
| s4               | 0.11.86   | x86_64-msvc-v4       | system    | x86_64-pc-windows-msvc | avx,avx2,avx512bw,avx512cd,avx512dq,avx512f,avx512vl,bmi1,bmi2,cmpxchg16b,f16c,fma,fxsr,lzcnt,movbe,popcnt,sse,sse2,sse3,sse4.1,sse4.2,ssse3,xsave | 3         |     9.29 ± 0.37 |
| evtx_dump.py     | 0.8.1     |                      |           | Python 3.13.14         |                                                                                                                                                    | 2         |  442.51 ± 11.14 |
| evtx_dump (Rust) | 0.18.0    |                      |           | Windows                |                                                                                                                                                    |           |     6.39 ± 0.25 |
| EvtxECmd         | 2026.12.0 |                      |           | .NET                   |                                                                                                                                                    |           |   355.55 ± 5.17 |

CPU Model: AMD Ryzen 7 9700X 8-Core Processor

CPU Cores: 16

Operating System: Windows 11 Pro
