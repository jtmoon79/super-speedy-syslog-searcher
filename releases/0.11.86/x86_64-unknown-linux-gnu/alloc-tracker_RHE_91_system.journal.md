# `RHE_91_system.journal`

## `--version`

```text
s4 (Super Speedy Syslog Searcher)
Version: 0.11.86
MSRV: 1.99.1
Profile: alloc_tracker
Allocator: alloc_tracker
Features: alloc_tracker
Platform: x86_64-unknown-linux-gnu
Target OS: linux
Target OS Family: unix
Arch: x86_64
CPU Target: default
CPU Features: fxsr,sse,sse2
Compiled Regular Expressions: 178
Compiler Version: 1.99.1
Rust Build Flags: 
Optimization Level: 0
Git Commit: 4a8f95caf4163dbdee46f109a5bf175cc91a80af
Build Date: 2026-12-24T04:44:01Z
License: MIT
Repository: https://github.com/jtmoon79/super-speedy-syslog-searcher
Author: James Thomas Moon

```

## Command

`$ ./target/alloc_tracker/s4 ./logs/programs/journal/RHE_91_system.journal`

## Allocator Tracking results

| **File:line:col**<br/>**Call Site** | **Thread<br/>ID** | **Thread<br/>Name** | **Allocations** | **Bytes** | **Bytes<br/>per Allocation** |
| :-- | ---: | :--- | ---: | ---: | ---: |
| [`src/readers/journalreader.rs:2110:58`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L2110)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::next_short` | 3 | `RHE_91_system.journal` | 6,243 | 81,159 (79.26 KiB) | 13 (13 B) |
| [`src/readers/journalreader.rs:1299:43`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L1299)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::Error_from_Errno` | 3 | `RHE_91_system.journal` | 2,823 | 237,132 (231.57 KiB) | 84 (84 B) |
| [`src/readers/journalreader.rs:1967:35`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L1967)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::next_short` | 3 | `RHE_91_system.journal` | 2,082 | 666,240 (650.62 KiB) | 320 (320 B) |
| [`src/readers/journalreader.rs:2110:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L2110)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::next_short` | 3 | `RHE_91_system.journal` | 2,081 | 16,648 (16.26 KiB) | 8 (8 B) |
| [`src/readers/journalreader.rs:1299:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L1299)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::Error_from_Errno` | 3 | `RHE_91_system.journal` | 1,882 | 60,224 (58.81 KiB) | 32 (32 B) |
| [`src/s4/s4.rs:3891:16`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3891)<br/>`s4[669288a6362bf32b]::s4::cli_process_args` | 1 | `main` | 165 | 17,879 (17.46 KiB) | 108 (108 B) |
| [`src/s4/s4.rs:2943:10`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L2943)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 38 | 11,663 (11.39 KiB) | 306 (306 B) |
| [`src/readers/journalreader.rs:2185:20`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L2185)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::next_short` | 3 | `RHE_91_system.journal` | 6 | 3,840 (3.75 KiB) | 640 (640 B) |
| [`src/s4/s4.rs:4203:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L4203)<br/>`s4[669288a6362bf32b]::s4::set_signal_handler` | 1 | `main` | 6 | 149 (149 B) | 24 (24 B) |
| [`src/s4/s4.rs:5907:14`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5907)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 4 | 286 (286 B) | 71 (71 B) |
| [`src/s4/s4.rs:382:21`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L382)<br/>`s4[669288a6362bf32b]::s4::LOCAL_NOW::__rust_std_internal_init_fn::{closure#0}` | 1 | `main` | 3 | 5,924 (5.79 KiB) | 1,974 (1.93 KiB) |
| [`src/s4/s4.rs:6005:66`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6005)<br/>`s4[669288a6362bf32b]::s4::processing_loop::recv_many_chan` | 1 | `main` | 3 | 240 (240 B) | 80 (80 B) |
| [`src/s4/s4.rs:459:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L459)<br/>`<s4[669288a6362bf32b]::s4::CLI_Color_Choice as clap_builder[639015aad05df3ec]::derive::ValueEnum>::to_possible_value` | 1 | `main` | 3 | 24 (24 B) | 8 (8 B) |
| [`src/s4/s4.rs:5900:13`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5900)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 2 | 3,960 (3.87 KiB) | 1,980 (1.93 KiB) |
| [`src/s4/s4.rs:5698:38`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5698)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 2 | 648 (648 B) | 324 (324 B) |
| [`src/readers/filehandlemanager.rs:545:18`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L545)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManagerState>::touch` | 3 | `RHE_91_system.journal` | 2 | 108 (108 B) | 54 (54 B) |
| [`src/readers/filehandlemanager.rs:418:48`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L418)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManagerState>::new` | 1 | `main` | 2 | 48 (48 B) | 24 (24 B) |
| [`src/libload/systemd_dlopen2.rs:505:24`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/libload/systemd_dlopen2.rs#L505)<br/>`s4lib[66b7b582ae5b6f6]::libload::systemd_dlopen2::load_library_systemd` | 1 | `main` | 2 | 39 (39 B) | 19 (19 B) |
| [`src/s4/s4.rs:3185:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3185)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 20,480 (20.00 KiB) | 20,480 (20.00 KiB) |
| [`src/s4/s4.rs:3091:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3091)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 10,240 (10.00 KiB) | 10,240 (10.00 KiB) |
| [`src/s4/s4.rs:3029:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3029)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 5,120 (5.00 KiB) | 5,120 (5.00 KiB) |
| [`src/s4/s4.rs:5731:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5731)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 2,580 (2.52 KiB) | 2,580 (2.52 KiB) |
| [`src/s4/s4.rs:2979:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L2979)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 2,560 (2.50 KiB) | 2,560 (2.50 KiB) |
| [`src/printer/printers.rs:896:32`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/printer/printers.rs#L896)<br/>`<s4lib[66b7b582ae5b6f6]::printer::printers::PrinterLogMessage>::new` | 1 | `main` | 1 | 2,056 (2.01 KiB) | 2,056 (2.01 KiB) |
| [`src/printer/printers.rs:895:21`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/printer/printers.rs#L895)<br/>`<s4lib[66b7b582ae5b6f6]::printer::printers::PrinterLogMessage>::new` | 1 | `main` | 1 | 2,056 (2.01 KiB) | 2,056 (2.01 KiB) |
| [`src/s4/s4.rs:6200:46`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6200)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 1,288 (1.26 KiB) | 1,288 (1.26 KiB) |
| [`src/printer/printers.rs:859:22`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/printer/printers.rs#L859)<br/>`<s4lib[66b7b582ae5b6f6]::printer::printers::PrinterLogMessage>::new` | 1 | `main` | 1 | 1,024 (1.00 KiB) | 1,024 (1.00 KiB) |
| [`src/s4/s4.rs:6073:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6073)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 980 (980 B) | 980 (980 B) |
| [`src/readers/filehandlemanager.rs:878:20`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L878)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManager>::new_open_max` | 1 | `main` | 1 | 384 (384 B) | 384 (384 B) |
| [`src/s4/s4.rs:5625:33`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5625)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 320 (320 B) | 320 (320 B) |
| [`src/readers/filehandlemanager.rs:949:18`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L949)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManager>::request_open_managed` | 3 | `RHE_91_system.journal` | 1 | 276 (276 B) | 276 (276 B) |
| [`src/s4/s4.rs:5486:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5486)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 276 (276 B) | 276 (276 B) |
| [`src/s4/s4.rs:5902:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5902)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 232 (232 B) | 232 (232 B) |
| [`src/s4/s4.rs:4161:51`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L4161)<br/>`s4[669288a6362bf32b]::s4::main` | 1 | `main` | 1 | 224 (224 B) | 224 (224 B) |
| [`src/s4/s4.rs:5493:49`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5493)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 148 (148 B) | 148 (148 B) |
| [`src/s4/s4.rs:6046:22`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6046)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 128 (128 B) | 128 (128 B) |
| [`src/libload/systemd_dlopen2.rs:444:26`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/libload/systemd_dlopen2.rs#L444)<br/>`s4lib[66b7b582ae5b6f6]::libload::systemd_dlopen2::set_systemd_journal_api` | 1 | `main` | 1 | 120 (120 B) | 120 (120 B) |
| [`src/s4/s4.rs:5495:39`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5495)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 100 (100 B) | 100 (100 B) |
| [`src/s4/s4.rs:2988:12`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L2988)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::FromArgMatches>::from_arg_matches_mut::{closure#0}` | 1 | `main` | 1 | 96 (96 B) | 96 (96 B) |
| [`src/readers/filepreprocessor.rs:2460:31`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filepreprocessor.rs#L2460)<br/>`s4lib[66b7b582ae5b6f6]::readers::filepreprocessor::process_path` | 1 | `main` | 1 | 93 (93 B) | 93 (93 B) |
| [`src/readers/filehandlemanager.rs:636:33`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L636)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManagerState>::retain_handle_unmanaged` | 3 | `RHE_91_system.journal` | 1 | 84 (84 B) | 84 (84 B) |
| [`src/s4/s4.rs:6050:28`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6050)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 84 (84 B) | 84 (84 B) |
| [`src/s4/s4.rs:6051:38`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6051)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 84 (84 B) | 84 (84 B) |
| [`src/readers/filehandlemanager.rs:1048:49`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L1048)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileHandleManager>::handle_reservations` | 1 | `main` | 1 | 84 (84 B) | 84 (84 B) |
| [`src/s4/s4.rs:5733:36`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5733)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 84 (84 B) | 84 (84 B) |
| [`src/readers/filepreprocessor.rs:2511:49`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filepreprocessor.rs#L2511)<br/>`s4lib[66b7b582ae5b6f6]::readers::filepreprocessor::process_path` | 1 | `main` | 1 | 56 (56 B) | 56 (56 B) |
| [`src/s4/s4.rs:5508:44`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5508)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 52 (52 B) | 52 (52 B) |
| [`src/s4/s4.rs:5729:32`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5729)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 52 (52 B) | 52 (52 B) |
| [`src/s4/s4.rs:5510:35`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5510)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 52 (52 B) | 52 (52 B) |
| [`src/s4/s4.rs:5512:41`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5512)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 52 (52 B) | 52 (52 B) |
| [`src/s4/s4.rs:3909:33`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3909)<br/>`s4[669288a6362bf32b]::s4::cli_process_args` | 1 | `main` | 1 | 48 (48 B) | 48 (48 B) |
| [`src/readers/journalreader.rs:1149:21`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L1149)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::new` | 3 | `RHE_91_system.journal` | 1 | 46 (46 B) | 46 (46 B) |
| [`src/s4/s4.rs:5263:14`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5263)<br/>`s4[669288a6362bf32b]::s4::exec_journalprocessor` | 3 | `RHE_91_system.journal` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/readers/journalreader.rs:3064:32`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L3064)<br/>`<s4lib[66b7b582ae5b6f6]::readers::journalreader::JournalReader>::summary_complete` | 3 | `RHE_91_system.journal` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/readers/filehandlemanager.rs:372:24`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filehandlemanager.rs#L372)<br/>`<s4lib[66b7b582ae5b6f6]::readers::filehandlemanager::FileEntryManaged>::new` | 3 | `RHE_91_system.journal` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/readers/filepreprocessor.rs:2511:88`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filepreprocessor.rs#L2511)<br/>`s4lib[66b7b582ae5b6f6]::readers::filepreprocessor::process_path` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/s4/s4.rs:5783:26`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5783)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/s4/s4.rs:3936:34`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3936)<br/>`s4[669288a6362bf32b]::s4::cli_process_args` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/s4/s4.rs:5625:61`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5625)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/readers/filepreprocessor.rs:2456:33`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filepreprocessor.rs#L2456)<br/>`s4lib[66b7b582ae5b6f6]::readers::filepreprocessor::process_path` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/s4/s4.rs:5783:18`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5783)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 45 (45 B) | 45 (45 B) |
| [`src/s4/s4.rs:3244:10`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3244)<br/>`s4[669288a6362bf32b]::s4::cli_process_tz_offset` | 1 | `main` | 1 | 40 (40 B) | 40 (40 B) |
| [`src/s4/s4.rs:6052:30`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6052)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 36 (36 B) | 36 (36 B) |
| [`src/s4/s4.rs:6394:62`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6394)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 36 (36 B) | 36 (36 B) |
| [`src/s4/s4.rs:6079:52`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6079)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 36 (36 B) | 36 (36 B) |
| [`src/s4/s4.rs:5750:30`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5750)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 32 (32 B) | 32 (32 B) |
| [`src/s4/s4.rs:5903:47`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5903)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 32 (32 B) | 32 (32 B) |
| [`src/readers/journalreader.rs:540:22`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/journalreader.rs#L540)<br/>`s4lib[66b7b582ae5b6f6]::readers::journalreader::KEY_SOURCE_REALTIME_TIMESTAMP_CSTR::{closure#0}` | 3 | `RHE_91_system.journal` | 1 | 27 (27 B) | 27 (27 B) |
| [`src/s4/s4.rs:5905:29`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5905)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 21 (21 B) | 21 (21 B) |
| [`src/readers/helpers.rs:198:5`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/helpers.rs#L198)<br/>`s4lib[66b7b582ae5b6f6]::readers::helpers::basename` | 1 | `main` | 1 | 21 (21 B) | 21 (21 B) |
| [`src/s4/s4.rs:3243:28`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3243)<br/>`s4[669288a6362bf32b]::s4::cli_process_tz_offset` | 1 | `main` | 1 | 20 (20 B) | 20 (20 B) |
| [`src/s4/s4.rs:3009:13`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3009)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:2998:12`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L2998)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:2988:12`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L2988)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3101:23`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3101)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3070:20`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3070)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3113:23`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3113)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3041:17`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3041)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3159:21`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3159)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3147:28`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3147)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3027:16`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3027)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3134:24`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3134)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3123:25`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3123)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3055:18`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3055)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3183:24`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3183)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3193:14`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3193)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3089:24`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3089)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/s4/s4.rs:3171:19`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3171)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args` | 1 | `main` | 1 | 16 (16 B) | 16 (16 B) |
| [`src/printer/printers.rs:861:28`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/printer/printers.rs#L861)<br/>`<s4lib[66b7b582ae5b6f6]::printer::printers::PrinterLogMessage>::new` | 1 | `main` | 1 | 14 (14 B) | 14 (14 B) |
| [`src/libload/systemd_dlopen2.rs:508:60`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/libload/systemd_dlopen2.rs#L508)<br/>`s4lib[66b7b582ae5b6f6]::libload::systemd_dlopen2::load_library_systemd` | 1 | `main` | 1 | 13 (13 B) | 13 (13 B) |
| [`src/s4/s4.rs:3024:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3024)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#0}` | 1 | `main` | 1 | 8 (8 B) | 8 (8 B) |
| [`src/s4/s4.rs:3867:51`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3867)<br/>`s4[669288a6362bf32b]::s4::unescape::unescape_str` | 1 | `main` | 1 | 8 (8 B) | 8 (8 B) |
| [`src/s4/s4.rs:5888:26`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5888)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 8 (8 B) | 8 (8 B) |
| [`src/readers/filepreprocessor.rs:1147:10`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/readers/filepreprocessor.rs#L1147)<br/>`s4lib[66b7b582ae5b6f6]::readers::filepreprocessor::pathbuf_to_filetype_impl` | 1 | `main` | 1 | 7 (7 B) | 7 (7 B) |
| [`src/s4/s4.rs:3156:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3156)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#3}` | 1 | `main` | 1 | 5 (5 B) | 5 (5 B) |
| [`src/s4/s4.rs:3180:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3180)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#5}` | 1 | `main` | 1 | 5 (5 B) | 5 (5 B) |
| [`src/s4/s4.rs:6090:26`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L6090)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 4 (4 B) | 4 (4 B) |
| [`src/s4/s4.rs:5759:10`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L5759)<br/>`s4[669288a6362bf32b]::s4::processing_loop` | 1 | `main` | 1 | 4 (4 B) | 4 (4 B) |
| [`src/s4/s4.rs:3168:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3168)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#4}` | 1 | `main` | 1 | 4 (4 B) | 4 (4 B) |
| [`src/s4/s4.rs:3131:27`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3131)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#1}` | 1 | `main` | 1 | 1 (1 B) | 1 (1 B) |
| [`src/s4/s4.rs:3131:9`](https://github.com/jtmoon79/super-speedy-syslog-searcher/blob/46833c08105a145b810df02873146f24938c5406/src/s4/s4.rs#L3131)<br/>`<s4[669288a6362bf32b]::s4::CLI_Args as clap_builder[639015aad05df3ec]::derive::Args>::augment_args::{closure#1}` | 1 | `main` | 1 | 1 (1 B) | 1 (1 B) |


## Allocator Tracking summary

| **tracked** | **bytes** | **calls** | **about** |
| :--- | ---: | ---: | :--- |
| normal allocations | 1,158,830 | 15,432 | normal program allocations; this is the most useful number |
| total deallocations | 201,226,827 | 329,031 | includes normal program deallocations and tracking deallocations |
| current outstanding | 81,786,329 | | outstanding allocated bytes as of this print |

## Allocator Tracking internals

| **tracked** | **bytes** | **calls** | **about** |
| :--- | ---: | ---: | :--- |
| total from tracking | 281,854,301 | 434,282 | tracking allocations; not part of the normal program allocations |
| tracking from backtrace | 280,141,033 | | tracking allocations specifically for `backtrace::trace` and `backtrace::resolve_frame`; subset of "total from tracking" |
| tracking from other | 1,713,268 | | other tracking allocations, not "from backtrace"; subset of "total from tracking" |
| ratio tracking to normal| 100 to 0 | 100 to 4 | ratio of tracking allocations/calls to normal program allocations/calls |
| diff table vs total | 0 | 0 | sanity check of total numbers and table numbers; should be 0 |

| **parameter** | **value** | **about** |
| :--- | ---: | :--- |
| frame depth | 1 | max depth of backtraced frames for each allocation call site; env var "S4_ALLOC_TRACKER_DEPTH" |
| call sites | 101 | entries in the table above |
| cached file names | 7 | |
| cached function names | 35 | |
| cached thread names | 2 | |

*2026-12-24 22:36:45.318099215 -08:00*
