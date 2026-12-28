// src/printer/summary.rs

//! CLI option `--summary` printing functions.
//! Only used by `s4.rs`.

#![allow(non_camel_case_types)]

use std::collections::{
    BTreeMap,
    HashMap,
};
use std::fmt;
use std::path::PathBuf;
use std::str;
use std::time::Instant;

use ::chrono::{
    DateTime,
    Datelike,
    Local,
    TimeZone,
    Timelike,
};
use ::current_platform::CURRENT_PLATFORM;
#[allow(unused_imports)]
use ::si_trace_print::{
    defn,
    defo,
    defx,
    defñ,
    den,
    deo,
    dex,
    deñ,
};

use crate::common::{
    debug_panic,
    AllocatorChosen,
    Count,
    DurOutOfOrderMax,
    FPath,
    FileType,
    FileTypeArchive,
    LogMessageType,
    PathId,
    SetPathId,
    FIXEDOFFSET0,
    SUBPATH_SEP,
};
use crate::data::common::LogMessage;
use crate::data::datetime::{
    DateTimeL,
    DateTimeLOpt,
    //DateTimeParseDatasCompiledCount,
    DateTimeParseInstr,
    Utc,
    DATETIME_PARSE_DATAS,
    DATETIME_PARSE_DATAS_LEN,
    DATETIME_PARSE_DATAS_LEN_MAX,
};
use crate::data::asl::Asl;
use crate::data::etl::Etl;
use crate::data::evtx::Evtx;
use crate::data::fixedstruct::FixedStruct;
use crate::data::journal::JournalEntry;
use crate::data::sysline::SyslineP;
use crate::debug::printers::{
    de_err,
    de_wrn,
    e_err,
};
use crate::libload::systemd_dlopen2::LOAD_LIBRARY_SYSTEMD_PATH;
use crate::printer::printers::{
    fpath_to_prependpath,
    print_colored_stderr,
    Color,
    ColorChoice,
    PrinterLogMessage,
    color_dimmed,
    COLOR_ERROR,
    COLOR_WARN,
};
use crate::readers::blockreader::SummaryBlockReader;
use crate::readers::filehandlemanager::SummaryFileHandleManager;
use crate::readers::filepreprocessor::ProcessPathResult;
use crate::readers::fixedstructreader::SummaryFixedStructReader;
use crate::readers::linereader::{
    LINE_SEARCH_MAX,
    SummaryLineReader,
};
use crate::readers::summary::{
    Summary,
    SummaryOpt,
    SummaryReaderData,
};
use crate::readers::syslinereader::SummarySyslineReader;
use crate::readers::syslogprocessor::FileProcessingResultBlockZero;
use crate::data::odl::Odl;

pub type MapPathIdSummaryPrint = BTreeMap<PathId, SummaryPrinted>;
pub type MapPathIdSummary = HashMap<PathId, Summary>;
pub type MapPathIdToProcessPathResult = HashMap<PathId, ProcessPathResult>;
pub type MapPathIdToProcessPathResultOrdered = BTreeMap<PathId, ProcessPathResult>;
pub type MapPathIdToFPath = BTreeMap<PathId, FPath>;
pub type MapPathIdToColor = HashMap<PathId, Color>;
pub type MapPathIdToPrinterLogMessage = HashMap<PathId, PrinterLogMessage>;
pub type MapPathIdToModifiedTime = HashMap<PathId, DateTimeLOpt>;
pub type MapPathIdToFileProcessingResultBlockZero = HashMap<PathId, FileProcessingResultBlockZero>;
pub type MapPathIdToFileType = HashMap<PathId, FileType>;
pub type MapPathIdToStackSize = HashMap<PathId, usize>;
pub type MapPathIdToLogMessageType = HashMap<PathId, LogMessageType>;

/// Print the various caching statistics.
const OPT_SUMMARY_PRINT_CACHE_STATS: bool = true;

/// Print the various drop statistics.
const OPT_SUMMARY_PRINT_DROP_STATS: bool = true;

/// For printing various levels of indentation.
const OPT_SUMMARY_PRINT_INDENT1: &str = "  ";
const OPT_SUMMARY_PRINT_INDENT2: &str = "    ";
const OPT_SUMMARY_PRINT_INDENT3: &str = "      ";

/// datetime format for primary printing of datetime
const DATETIMEFMT: &str = "%Y-%m-%d %H:%M:%S %:z";
/// datetime format for secondary printing of datetime
const DATETIMEFMT_SEC: &str = "%Y-%m-%d %H:%M:%S.%6f %:z";

/// Format nonzero duration components, preserving fractional milliseconds.
pub(crate) fn seconds_to_dhmsm(duration: DurOutOfOrderMax) -> String {
    let seconds = duration.as_secs();
    let mut parts = Vec::new();
    for (value, unit) in [
        (seconds / 86400, "d"),
        (seconds / 3600 % 24, "h"),
        (seconds / 60 % 60, "m"),
        (seconds % 60, "s"),
    ] {
        if value != 0 {
            parts.push(format!("{}{}", value, unit));
        }
    }
    let nanos = duration.subsec_nanos();
    if nanos != 0 {
        let millis = nanos / 1_000_000;
        let fraction = nanos % 1_000_000;
        if fraction == 0 {
            parts.push(format!("{}ms", millis));
        } else {
            let fraction = format!("{:06}", fraction);
            parts.push(format!("{}.{}ms", millis, fraction.trim_end_matches('0')));
        }
    }

    parts.join(" ")
}

fn print_dimmed(
    s: &String,
    color_choice_opt: Option<ColorChoice>,
) {
    let color_dimmed_ = color_dimmed();
    print_colored_stderr(
        color_dimmed_,
        color_choice_opt,
        s.as_bytes()
    );
}

/// print the passed `DateTimeL` as UTC with dimmed color
fn print_datetime_utc_dimmed(
    dt: &DateTimeL,
    color_choice_opt: Option<ColorChoice>,
) {
    let dt_utc = dt.with_timezone(&FIXEDOFFSET0);
    let dt_utc_s = dt_utc.format(DATETIMEFMT_SEC);
    let s = format!("({})", dt_utc_s);
    print_dimmed(&s, color_choice_opt);
}

/// print the passed `DateTimeL` as-is and with UTC dimmed color
fn print_datetime_asis_utc_dimmed(
    dt: &DateTimeL,
    color_choice_opt: Option<ColorChoice>,
) {
    let dt_s = dt.format(DATETIMEFMT);
    eprint!("{} ", dt_s);
    let dt_utc = dt.with_timezone(&FIXEDOFFSET0);
    let dt_utc_s = dt_utc.format(DATETIMEFMT_SEC);
    let s = format!("({})", dt_utc_s);
    print_dimmed(&s, color_choice_opt);
}

/// Statistics about the main processing thread's printing activity.
/// Used with CLI option `--summary`.
#[derive(Copy, Clone, Default)]
pub struct SummaryPrinted {
    /// count of bytes printed
    pub bytes: Count,
    /// count of stdout.flush calls
    pub flushed: Count,
    /// underlying `LogMessageType`
    pub logmessagetype: LogMessageType,
    /// count of `Lines` printed
    pub lines: Count,
    /// count of `Syslines` printed
    pub syslines: Count,
    /// count of `FixedStruct` printed
    pub fixedstructentries: Count,
    /// count of Apple System Log events printed
    pub aslentries: Count,
    /// count of `Etl` printed
    pub etlentries: Count,
    /// count of `Evtx` printed
    pub evtxentries: Count,
    /// count of `JournalEntry` printed
    pub journalentries: Count,
    /// count of native `Odl` events printed
    pub odlentries: Count,
    pub aulentries: Count,
    /// last datetime printed
    pub dt_first: DateTimeLOpt,
    pub dt_last: DateTimeLOpt,
}

pub type SummaryPrintedOpt = Option<SummaryPrinted>;

impl fmt::Debug for SummaryPrinted {
    fn fmt(
        &self,
        f: &mut fmt::Formatter,
    ) -> fmt::Result {
        f.debug_struct("Printed:")
            .field("bytes", &self.bytes)
            .field("flushes", &self.flushed)
            .field("lines", &self.lines)
            .field("syslines", &self.syslines)
            .field(
                "dt_first",
                &format_args!(
                    "{}",
                    match self.dt_first {
                        Some(dt) => {
                            dt.to_string()
                        }
                        None => {
                            String::from("None")
                        }
                    }
                ),
            )
            .field(
                "dt_last",
                &format_args!(
                    "{}",
                    match self.dt_last {
                        Some(dt) => {
                            dt.to_string()
                        }
                        None => {
                            String::from("None")
                        }
                    }
                ),
            )
            .finish()
    }
}

impl SummaryPrinted {
    pub fn new(logmessagetype: LogMessageType) -> SummaryPrinted {
        SummaryPrinted {
            bytes: 0,
            flushed: 0,
            logmessagetype,
            lines: 0,
            syslines: 0,
            fixedstructentries: 0,
            aslentries: 0,
            etlentries: 0,
            evtxentries: 0,
            journalentries: 0,
            odlentries: 0,
            aulentries: 0,
            dt_first: None,
            dt_last: None,
        }
    }

    /// Print a `SummaryPrinted` with color on stderr for a file.
    ///
    /// Mimics debug print but with colorized zero values.
    /// Only colorize if associated `SummaryOpt` has corresponding
    /// non-zero values.
    pub fn print_colored_stderr(
        &self,
        color_choice_opt: Option<ColorChoice>,
        summary_opt: &SummaryOpt,
        indent1: &str,
        indent2: &str,
    ) {
        let summary: &Summary = match summary_opt {
            Some(s) => s,
            None => return,
        };
        let (
            summaryblockreader_opt,
            summarylinereader_opt,
            summarysyslinereader_opt,
            _summarysyslogprocessor_opt,
            summaryfixedstructreader_opt,
            summaryaslreader_opt,
            summaryetlreader_opt,
            summaryevtxreader_opt,
            summaryjournalreader_opt,
        ) = match &summary.readerdata {
            SummaryReaderData::Aul(_) => {
                eprintln!("{}Printed:", indent1);
                eprintln!("{}Events        : {}", indent2, self.aulentries);
                eprintln!("{}Bytes         : {}", indent2, self.bytes);
                eprintln!("{}Flushes       : {}", indent2, self.flushed);
                if let Some(dt) = self.dt_first {
                    eprint!("{}Datetime First: ", indent2);
                    print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                    eprintln!();
                }
                if let Some(dt) = self.dt_last {
                    eprint!("{}Datetime Last : ", indent2);
                    print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                    eprintln!();
                }
                return;
            }
            SummaryReaderData::Odl(statistics) => {
                eprintln!("{}Printed:", indent1);
                eprintln!("{}Events        : {}", indent2, self.odlentries);
                eprintln!("{}Bytes         : {}", indent2, self.bytes);
                eprintln!("{}Flushes       : {}", indent2, self.flushed);
                eprintln!("{}Event Largest Processed: {}", indent2, statistics.odlreader_event_largest_processed);
                eprintln!("{}Event Largest Accepted : {}", indent2, statistics.odlreader_event_largest_accepted);
                if let Some(dt) = self.dt_first {
                    eprint!("{}Datetime First: ", indent2);
                    print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                    eprintln!();
                }
                if let Some(dt) = self.dt_last {
                    eprint!("{}Datetime Last : ", indent2);
                    print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                    eprintln!();
                }
                return;
            }
            // `Dummy` may occur for files without adequate read permissions
            SummaryReaderData::Dummy => return,
            SummaryReaderData::Syslog(
                (
                    summaryblockreader,
                    summarylinereader,
                    summarysyslinereader,
                    summarysyslogprocessor,
                )
            ) => (
                    Some(summaryblockreader),
                    Some(summarylinereader),
                    Some(summarysyslinereader),
                    Some(summarysyslogprocessor),
                    None,
                    None,
                    None,
                    None,
                    None,
                ),
            SummaryReaderData::FixedStruct(
                (
                    summaryblockreader,
                    summaryfixedstructreader,
                )
            ) => {
                (
                    Some(summaryblockreader),
                    None,
                    None,
                    None,
                    Some(summaryfixedstructreader),
                    None,
                    None,
                    None,
                    None,
                )
            }
            SummaryReaderData::Asl(summaryaslreader) => {
                (
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(summaryaslreader),
                    None,
                    None,
                    None,
                )
            }
            SummaryReaderData::Etl(summaryetlreader) => {
                (
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(summaryetlreader),
                    None,
                    None,
                )
            }
            SummaryReaderData::Evtx(summaryevtxreader) => {
                (
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(summaryevtxreader),
                    None,
                )
            }
            SummaryReaderData::Journal(summaryjournalreader) => {
                (
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(summaryjournalreader),
                )
            }
        };
        eprintln!("{}Printed:", indent1);

        if summaryblockreader_opt.is_some() {
            eprintln!("{}Bytes         : {}", indent2, self.bytes);
            eprintln!("{}Flushes       : {}", indent2, self.flushed);
            if summarylinereader_opt.is_some() {
                eprintln!("{}Lines         : {}", indent2, self.lines);
            }
        }
        if summaryfixedstructreader_opt.is_some() {
            eprintln!("{}Entries       : {}", indent2, self.fixedstructentries);
        }
        if summarysyslinereader_opt.is_some() {
            eprintln!("{}Syslines      : {}", indent2, self.syslines);
        }
        if summarylinereader_opt.is_some() {
            if let Some(dt) = self.dt_first {
                eprint!("{}Datetime First: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
            if let Some(dt) = self.dt_last {
                eprint!("{}Datetime Last : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
        }
        if let Some(summaryaslreader) = summaryaslreader_opt {
            eprintln!("{}Bytes         : {}", indent2, self.bytes);
            eprintln!("{}Flushes       : {}", indent2, self.flushed);
            eprintln!("{}Events        : {}", indent2, summaryaslreader.aslreader_events_accepted);
            if let Some(dt) = summaryaslreader.aslreader_datetime_first_accepted {
                eprint!("{}Datetime First: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
            match summaryaslreader.aslreader_datetime_last_accepted {
                Some(dt) => {
                    eprint!("{}Datetime Last : ", indent2);
                    print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                    eprintln!();
                    debug_assert!(summaryaslreader.aslreader_datetime_first_accepted.is_some());
                }
                None => {
                    debug_assert!(summaryaslreader.aslreader_datetime_first_accepted.is_none());
                }
            }
        }

        if let Some(summaryetlreader) = summaryetlreader_opt {
            eprintln!("{}Bytes         : {}", indent2, self.bytes);
            eprintln!("{}Flushes       : {}", indent2, self.flushed);
            eprintln!("{}Events        : {}", indent2, self.etlentries);
            eprintln!(
                "{}Event largest processed: {} (bytes)",
                indent2, summaryetlreader.etlreader_event_largest_processed
            );
            eprintln!(
                "{}Event largest accepted : {} (bytes)",
                indent2, summaryetlreader.etlreader_event_largest_accepted
            );
            if let Some(dt) = summaryetlreader.etlreader_datetime_first_accepted {
                eprint!("{}Datetime First: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
            if let Some(dt) = summaryetlreader.etlreader_datetime_last_accepted {
                eprint!("{}Datetime Last : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
        }

        if let Some(summaryevtxreader) = summaryevtxreader_opt {
            eprintln!("{}Bytes         : {}", indent2, self.bytes);
            eprintln!("{}Flushes       : {}", indent2, self.flushed);
            eprintln!("{}Events        : {}", indent2, self.evtxentries);
            eprintln!(
                "{}Event Largest Processed: {} (bytes)",
                indent2, summaryevtxreader.evtxreader_event_largest_processed
            );
            eprintln!(
                "{}Event Largest Accepted : {} (bytes)",
                indent2, summaryevtxreader.evtxreader_event_largest_accepted
            );
            if let Some(dt) = summaryevtxreader.evtxreader_datetime_first_accepted {
                eprint!("{}Datetime First: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
            if let Some(dt) = summaryevtxreader.evtxreader_datetime_last_accepted {
                eprint!("{}Datetime Last : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
        }

        if let Some(summaryjournalreader) = summaryjournalreader_opt {
            eprintln!("{}Bytes         : {}", indent2, self.bytes);
            eprintln!("{}Flushes       : {}", indent2, self.flushed);
            eprintln!("{}Journal Events: {}", indent2, self.journalentries);
            eprintln!(
                "{}Journal Event Largest Processed: {} (bytes)",
                indent2, summaryjournalreader.journalreader_journal_event_largest_processed,
            );
            eprintln!(
                "{}Journal Event Largest Accepted : {} (bytes)",
                indent2, summaryjournalreader.journalreader_journal_event_largest_accepted,
            );
            if let Some(dt) = summaryjournalreader.journalreader_datetime_first_accepted {
                eprint!("{}Datetime First: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
            if let Some(dt) = summaryjournalreader.journalreader_datetime_last_accepted {
                eprint!("{}Datetime Last : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, color_choice_opt);
                eprintln!();
            }
        }
    }

    fn summaryprint_update_dt(
        &mut self,
        dt: &DateTimeL,
    ) {
        defñ!();
        match self.dt_first {
            Some(dt_first) => {
                if dt < &dt_first {
                    self.dt_first = Some(*dt);
                };
            }
            None => {
                self.dt_first = Some(*dt);
            }
        };
        match self.dt_last {
            Some(dt_last) => {
                if dt > &dt_last {
                    self.dt_last = Some(*dt);
                };
            }
            None => {
                self.dt_last = Some(*dt);
            }
        };
    }

    /// Update a `SummaryPrinted` with information from a printed `Sysline`.
    pub fn summaryprint_update_sysline(
        &mut self,
        syslinep: &SyslineP,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        // TODO: can `All` be removed here?
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::Sysline | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.syslines += 1;
        self.lines += (*syslinep).count_lines();
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt((*syslinep).dt());
    }

    /// Update a `SummaryPrinted` with information from a printed `FixedStruct`.
    pub fn summaryprint_update_fixedstruct(
        &mut self,
        entry: &FixedStruct,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::FixedStruct | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.fixedstructentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(entry.dt());
    }

    pub fn summaryprint_update_asl(
        &mut self,
        asl: &Asl,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::Asl | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.aslentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(asl.dt());
    }

    /// Update a `SummaryPrinted` with information from a printed `Etl`.
    pub fn summaryprint_update_etl(
        &mut self,
        etl: &Etl,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::Etl | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.etlentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(etl.dt());
    }

    pub fn summaryprint_update_odl(
        &mut self,
        odl: &Odl,
        printed: Count,
        flushed: Count,
    ) {
        debug_assert!(matches!(self.logmessagetype, LogMessageType::Odl | LogMessageType::All));
        self.odlentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(odl.dt());
    }

    pub fn summaryprint_update_aul(&mut self, dt: &DateTimeL, printed: Count, flushed: Count) {
        self.aulentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(dt);
    }

    pub fn summaryprint_map_update_odl(
        odl: &Odl,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        map_.entry(*pathid)
            .or_insert_with(|| SummaryPrinted::new(LogMessageType::Odl))
            .summaryprint_update_odl(odl, printed, flushed);
    }

    /// Update a `SummaryPrinted` with information from a printed `Evtx`.
    pub fn summaryprint_update_evtx(
        &mut self,
        evtx: &Evtx,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        // TODO: can `All` be removed here?
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::Evtx | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.evtxentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(evtx.dt());
    }

    pub fn summaryprint_update_journalentry(
        &mut self,
        journalentry: &JournalEntry,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        // TODO: can `All` be removed here?
        debug_assert!(
            matches!(self.logmessagetype, LogMessageType::Journal | LogMessageType::All),
            "Unexpected LogMessageType {:?}", self.logmessagetype,
        );
        self.journalentries += 1;
        self.bytes += printed;
        self.flushed += flushed;
        self.summaryprint_update_dt(journalentry.dt());
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for a `Sysline`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_sysline(
        syslinep: &SyslineP,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_sysline(syslinep, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::Sysline);
                sp.summaryprint_update_sysline(syslinep, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for a `FixedStruct`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_fixedstruct(
        fixedstruct: &FixedStruct,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_fixedstruct(fixedstruct, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::FixedStruct);
                sp.summaryprint_update_fixedstruct(fixedstruct, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for an ASL event.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_asl(
        asl: &Asl,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_asl(asl, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::Asl);
                sp.summaryprint_update_asl(asl, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for a `Etl`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_etl(
        etl: &Etl,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_etl(etl, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::Etl);
                sp.summaryprint_update_etl(etl, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for a `FixedStruct`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_evtx(
        evtx: &Evtx,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_evtx(evtx, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::Evtx);
                sp.summaryprint_update_evtx(evtx, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted` for a `JournalEntry`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn summaryprint_map_update_journalentry(
        journalentry: &JournalEntry,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match map_.get_mut(pathid) {
            Some(sp) => {
                sp.summaryprint_update_journalentry(journalentry, printed, flushed);
            }
            None => {
                let mut sp = SummaryPrinted::new(LogMessageType::Journal);
                sp.summaryprint_update_journalentry(journalentry, printed, flushed);
                map_.insert(*pathid, sp);
            }
        };
    }

    /// Update a mapping of `PathId` to `SummaryPrinted`.
    ///
    /// Helper function to function `processing_loop`.
    pub fn _summaryprint_map_update(
        logmessage: &LogMessage,
        pathid: &PathId,
        map_: &mut MapPathIdSummaryPrint,
        printed: Count,
        flushed: Count,
    ) {
        defñ!();
        match logmessage {
            LogMessage::Odl(odl) => Self::summaryprint_map_update_odl(odl, pathid, map_, printed, flushed),
            LogMessage::Aul(_) => map_.entry(*pathid)
                .or_insert_with(|| Self::new(LogMessageType::Aul))
                .summaryprint_update_aul(logmessage.dt(), printed, flushed),
            LogMessage::Etl(etl) => Self::summaryprint_map_update_etl(etl, pathid, map_, printed, flushed),
            LogMessage::Evtx(evtx) => Self::summaryprint_map_update_evtx(evtx, pathid, map_, printed, flushed),
            LogMessage::FixedStruct(entry) => {
                Self::summaryprint_map_update_fixedstruct(
                    entry, pathid, map_, printed, flushed
                )
            }
            LogMessage::Journal(journalentry) => {
                Self::summaryprint_map_update_journalentry(
                    journalentry, pathid, map_, printed, flushed
                )
            }
            LogMessage::Asl(asl) => {
                Self::summaryprint_map_update_asl(
                    asl, pathid, map_, printed, flushed
                )
            }
            LogMessage::Sysline(syslinep) => {
                Self::summaryprint_map_update_sysline(syslinep, pathid, map_, printed, flushed)
            }
        }
    }
}

/// Helper to function `processing_loop`.
#[inline(always)]
pub fn summary_update(
    pathid: &PathId,
    summary: Summary,
    map_: &mut MapPathIdSummary,
) {
    if let Some(val) = map_.insert(*pathid, summary) {
        eprintln!(
            "Error: processing_loop: map_pathid_summary already contains key {:?} with {:?}, overwritten",
            pathid, val
        );
    };
}

/// Helper to function `print_summary`
pub(crate) fn summary_longest_line_sysline(map_pathid_summary: &MapPathIdSummary) -> (Count, Count) {
    let mut longest_line: Count = 0;
    let mut longest_sysline: Count = 0;
    for summary in map_pathid_summary.values() {
        if let SummaryReaderData::Syslog((
            _summaryblockreader,
            summarylinereader,
            summarysyslinereader,
            _summarysyslogprocessor,
        )) = &summary.readerdata
        {
            longest_line = std::cmp::max(longest_line, summarylinereader.linereader_line_longest_processed);
            longest_sysline = std::cmp::max(longest_sysline, summarysyslinereader.syslinereader_sysline_longest);
        }
    }

    (longest_line, longest_sysline)
}

/// Helper to function `print_summary`
pub(crate) fn summary_largest_etl_event(map_pathid_summary: &MapPathIdSummary) -> (Count, Count) {
    let mut largest_processed: Count = 0;
    let mut largest_accepted: Count = 0;
    for summary in map_pathid_summary.values() {
        if let SummaryReaderData::Etl(summaryetlreader) = &summary.readerdata {
            largest_processed = std::cmp::max(
                largest_processed,
                summaryetlreader.etlreader_event_largest_processed,
            );
            largest_accepted = std::cmp::max(
                largest_accepted,
                summaryetlreader.etlreader_event_largest_accepted,
            );
        }
    }

    (largest_processed, largest_accepted)
}

/// Helper to function `print_summary`
pub(crate) fn summary_largest_evtx_event(map_pathid_summary: &MapPathIdSummary) -> (Count, Count) {
    let mut largest_processed: Count = 0;
    let mut largest_accepted: Count = 0;
    for summary in map_pathid_summary.values() {
        if let SummaryReaderData::Evtx(summaryevtxreader) = &summary.readerdata {
            largest_processed = std::cmp::max(
                largest_processed,
                summaryevtxreader.evtxreader_event_largest_processed,
            );
            largest_accepted = std::cmp::max(
                largest_accepted,
                summaryevtxreader.evtxreader_event_largest_accepted,
            );
        }
    }

    (largest_processed, largest_accepted)
}

/// Helper to function `print_summary`
pub(crate) fn summary_largest_journal_event(map_pathid_summary: &MapPathIdSummary) -> (Count, Count) {
    let mut largest_processed: Count = 0;
    let mut largest_accepted: Count = 0;
    for summary in map_pathid_summary.values() {
        if let SummaryReaderData::Journal(summaryjournalreader) = &summary.readerdata {
            largest_processed = std::cmp::max(
                largest_processed,
                summaryjournalreader.journalreader_journal_event_largest_processed,
            );
            largest_accepted = std::cmp::max(
                largest_accepted,
                summaryjournalreader.journalreader_journal_event_largest_accepted,
            );
        }
    }

    (largest_processed, largest_accepted)
}

/// Print the entire `--summary`.
/// This is the "entry point" for print the summary of all files.
#[allow(clippy::too_many_arguments)]
pub fn print_summary(
    map_pathid_results: MapPathIdToProcessPathResult,
    map_pathid_results_invalid: MapPathIdToProcessPathResultOrdered,
    map_pathid_path: MapPathIdToFPath,
    map_pathid_modifiedtime: MapPathIdToModifiedTime,
    map_pathid_file_processing_result: MapPathIdToFileProcessingResultBlockZero,
    map_pathid_filetype: MapPathIdToFileType,
    map_pathid_stacksize: MapPathIdToStackSize,
    map_pathid_logmessagetype: MapPathIdToLogMessageType,
    map_pathid_color: MapPathIdToColor,
    mut map_pathid_summary: MapPathIdSummary,
    mut map_pathid_sumpr: MapPathIdSummaryPrint,
    summary_filehandlemanager: SummaryFileHandleManager,
    color_choice: ColorChoice,
    color_default: Color,
    paths_total: usize,
    paths_printed_logmessages: SetPathId,
    summaryprinted: SummaryPrinted,
    filter_dt_after_opt: &DateTimeLOpt,
    filter_dt_before_opt: &DateTimeLOpt,
    local_now: &DateTime<Local>,
    utc_now: &DateTime<Utc>,
    chan_recv_ok: Count,
    chan_recv_err: Count,
    start_time: Instant,
    named_temp_files_count: usize,
    temp_file_dir: PathBuf,
    thread_count: usize,
    thread_err_count: usize,
    allocator_chosen: AllocatorChosen,
) {
    let finish_time = Instant::now();
    // reset the text color to default
    print_colored_stderr(
        color_default,
        Some(color_choice),
        "".as_bytes()
    );
    // gather largest and accepted
    let (longest_line, longest_sysline) = summary_longest_line_sysline(&map_pathid_summary);
    let (etl_event_largest_processed, etl_event_largest_accepted) = summary_largest_etl_event(&map_pathid_summary);
    let (event_largest_processed, event_largest_accepted) = summary_largest_evtx_event(&map_pathid_summary);
    let (journal_event_largest_processed, journal_event_largest_accepted) = summary_largest_journal_event(&map_pathid_summary);
    let (odl_largest_processed, odl_largest_accepted) = map_pathid_summary
        .values()
        .filter_map(|summary| if let SummaryReaderData::Odl(stats) = &summary.readerdata { Some(stats) } else { None })
        .fold((0, 0), |(processed, accepted), stats| {
        (
            std::cmp::max(processed, stats.odlreader_event_largest_processed),
            std::cmp::max(accepted, stats.odlreader_event_largest_accepted),
        )
        });

    // sum total out-of-order counts
    let syslinereader_datetime_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match summary.logmessagetype {
            LogMessageType::Sysline => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let aslreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::Asl => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let aulreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter(|summary| summary.logmessagetype == LogMessageType::Aul)
        .map(Summary::datetime_out_of_order)
        .sum();
    let etlreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::Etl => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let evtxreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::Evtx => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let fixedstructreader_entries_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::FixedStruct => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let journalreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::Journal => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();
    let odlreader_out_of_order: Count = map_pathid_summary
        .values()
        .filter_map(|summary| match &summary.logmessagetype {
            LogMessageType::Odl => Some(summary.datetime_out_of_order()),
            _ => None,
        })
        .sum();

    // find largest out of order duration (if any)
    let empty: FPath = FPath::new();
    let syslinereader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Sysline => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );
    let aslreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Asl => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );

    let aulreader_out_of_order_max = map_pathid_summary
        .iter()
        .filter(|(_, summary)| summary.logmessagetype == LogMessageType::Aul)
        .filter_map(|(&pid, summary)| summary.datetime_out_of_order_max().map(|duration| (duration, pid)))
        .max();
    let etlreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Etl => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );
    let evtxreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Evtx => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );
    let fixedstructreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::FixedStruct => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );
    let journalreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Journal => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );
    let odlreader_pathid_outofordermax_fpath: Option<(PathId, DurOutOfOrderMax, FPath)> = map_pathid_summary
        .iter()
        .filter_map(|(pid, summary)| match summary.logmessagetype {
            LogMessageType::Odl => {
                summary.datetime_out_of_order_max().map(|ooom| (pid, ooom))
            },
            _ => None,
        })
        .max_by_key(|(pid, duration)|
            (*duration, *pid)
        )
        .map(|(pid, duration)|
            (
                *pid,
                duration,
                map_pathid_path.get(pid).unwrap_or(&empty).clone()
            )
        );

    // print details about all the valid files
    print_all_files_summaries(
        &map_pathid_path,
        &map_pathid_modifiedtime,
        &map_pathid_file_processing_result,
        &map_pathid_filetype,
        &map_pathid_stacksize,
        &map_pathid_logmessagetype,
        &map_pathid_color,
        &mut map_pathid_summary,
        &mut map_pathid_sumpr,
        &color_choice,
        &color_default,
    );
    // print a short note about the invalid files
    print_files_processpathresult(
        &map_pathid_results_invalid,
        &color_choice,
        &color_default,
        &COLOR_ERROR,
    );

    // here is the final printed summary of the all files
    eprintln!("Program summary:\n");
    eprintln!("Paths considered       : {}", paths_total);
    eprintln!("Paths not processed    : {}", map_pathid_results_invalid.len());
    eprintln!("Files processed        : {}", map_pathid_results.len());
    eprintln!("Files printed          : {}", paths_printed_logmessages.len());
    eprintln!("Printed bytes          : {}", summaryprinted.bytes);
    eprintln!("Printed flushes        : {}", summaryprinted.flushed);
    eprintln!("Printed Lines          : {}", summaryprinted.lines);
    eprintln!("Printed Syslines       : {}", summaryprinted.syslines);
    eprintln!("Printed ASL events     : {}", summaryprinted.aslentries);
    eprintln!("Printed ETL events     : {}", summaryprinted.etlentries);
    eprintln!("Printed EVTX events    : {}", summaryprinted.evtxentries);
    eprintln!("Printed FixedStruct    : {}", summaryprinted.fixedstructentries);
    eprintln!("Printed Journal events : {}", summaryprinted.journalentries);
    eprintln!("Printed ODL events     : {}", summaryprinted.odlentries);
    if map_pathid_filetype.values().any(|ft| matches!(ft, FileType::Aul { .. })) {
        eprintln!("Printed AUL events     : {}", summaryprinted.aulentries);
        eprint!("AUL events out of order: ");
        eprint_display_color_error(&aulreader_out_of_order, aulreader_out_of_order > 0, &color_choice);
        if let Some((duration, pid)) = aulreader_out_of_order_max {
            let path = map_pathid_path.get(&pid).unwrap_or(&empty);
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(path));
        } else {
            eprintln!();
        }
    }
    eprintln!("Line Maximum                   : {}", LINE_SEARCH_MAX);
    eprintln!("Line longest                   : {}", longest_line);
    eprintln!("Sysline longest                : {}", longest_sysline);
    eprintln!("ETL event largest processed    : {}", etl_event_largest_processed);
    eprintln!("ETL event largest accepted     : {}", etl_event_largest_accepted);
    eprintln!("EVTX event largest processed   : {}", event_largest_processed);
    eprintln!("EVTX event largest accepted    : {}", event_largest_accepted);
    eprintln!("Journal event largest processed: {}", journal_event_largest_processed);
    eprintln!("Journal event largest accepted : {}", journal_event_largest_accepted);
    eprintln!("ODL event largest processed    : {}", odl_largest_processed);
    eprintln!("ODL event largest accepted     : {}", odl_largest_accepted);

    eprint!("Syslines out of order          : ");
    eprint_display_color_error(&syslinereader_datetime_out_of_order, syslinereader_datetime_out_of_order > 0, &color_choice);
    match syslinereader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("ASL events out of order        : ");
    eprint_display_color_error(&aslreader_out_of_order, aslreader_out_of_order > 0, &color_choice);
    match aslreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("ETL events out of order        : ");
    eprint_display_color_error(&etlreader_out_of_order, etlreader_out_of_order > 0, &color_choice);
    match etlreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("EVTX events out of order       : ");
    eprint_display_color_error(&evtxreader_out_of_order, evtxreader_out_of_order > 0, &color_choice);
    match evtxreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("FixedStruct out of order       : ");
    eprint_display_color_error(&fixedstructreader_entries_out_of_order, fixedstructreader_entries_out_of_order > 0, &color_choice);
    match fixedstructreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("Journal events out of order    : ");
    eprint_display_color_error(&journalreader_out_of_order, journalreader_out_of_order > 0, &color_choice);
    match journalreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };
    eprint!("ODL events out of order        : ");
    eprint_display_color_error(&odlreader_out_of_order, odlreader_out_of_order > 0, &color_choice);
    match odlreader_pathid_outofordermax_fpath {
        Some((_, duration, fpath)) =>
            eprintln!(" largest {} ({})", seconds_to_dhmsm(duration), fpath_to_prependpath(&fpath)),
        None => eprintln!(),
    };

    eprintln!("Managed files max deflt: {}", summary_filehandlemanager.open_max_default);
    eprintln!("Managed files max adjus: {}", summary_filehandlemanager.open_max_adjusted);
    // TODO: print `count_hi` in yellow if it is ==max
    eprint!("Managed handles high   : ");
    eprintln_display_color_warn(
        &summary_filehandlemanager.managed_count_open_hi,
        |_| summary_filehandlemanager.managed_count_open_hi >= summary_filehandlemanager.open_max_adjusted,
        &color_choice
    );
    eprintln!("Managed+unmanaged high : {}", summary_filehandlemanager.count_hi);
    eprintln!("Managed request open   : {}", summary_filehandlemanager.request_open_calls);
    eprintln!("Managed request read   : {}", summary_filehandlemanager.request_read_calls);
    eprintln!("Managed read calls     : {}", summary_filehandlemanager.read_calls);
    eprintln!("Managed write calls    : {}", summary_filehandlemanager.write_calls);
    eprintln!("Managed seek calls     : {}", summary_filehandlemanager.seek_calls);
    eprintln!("Managed metadata calls : {}", summary_filehandlemanager.metadata_calls);
    eprintln!("Managed physical opens : {}", summary_filehandlemanager.physical_open_calls);
    eprintln!("Managed open errors    : {}", summary_filehandlemanager.physical_open_error_calls);
    eprintln!("Managed physical reopen: {}", summary_filehandlemanager.physical_reopen_calls);
    eprintln!("Managed evict succeed  : {}", summary_filehandlemanager.evict_succeed);
    eprintln!("Managed evict fails    : {}", summary_filehandlemanager.evict_fails);
    eprintln!("Unmanaged handles high : {}", summary_filehandlemanager.count_unmanaged_hi);
    eprintln!("Unmanaged request open : {}", summary_filehandlemanager.request_open_unmanaged_calls);
    eprintln!("Regex patterns known   : {}", DATETIME_PARSE_DATAS_LEN_MAX);
    eprintln!("Regex patterns compiled: {}", DATETIME_PARSE_DATAS_LEN);

    eprint!("Datetime filter -a     :");
    match filter_dt_after_opt {
        Some(dt) => {
            let dt_s = dt.format(DATETIMEFMT);
            eprint!(" {} ", dt_s);
            print_datetime_utc_dimmed(dt, Some(color_choice));
            eprintln!();
        }
        None => eprintln!(),
    }
    eprint!("Datetime printed first :");
    match summaryprinted.dt_first {
        Some(dt) => {
            let dt_s = dt.format(DATETIMEFMT);
            eprint!(" {} ", dt_s);
            print_datetime_utc_dimmed(&dt, Some(color_choice));
            eprintln!();
        }
        None => eprintln!(),
    }
    eprint!("Datetime printed last  :");
    match summaryprinted.dt_last {
        Some(dt) => {
            let dt_s = dt.format(DATETIMEFMT);
            eprint!(" {} ", dt_s);
            print_datetime_utc_dimmed(&dt, Some(color_choice));
            eprintln!();
        }
        None => eprintln!(),
    }
    eprint!("Datetime filter -b     :");
    match filter_dt_before_opt {
        Some(dt) => {
            let dt_s = dt.format(DATETIMEFMT);
            eprint!(" {} ", dt_s);
            print_datetime_utc_dimmed(dt, Some(color_choice));
            eprintln!();
        }
        None => eprintln!(),
    }
    // print the time now as this program sees it
    let local_now_s = local_now.format(DATETIMEFMT);
    eprint!("Datetime Now           : {} ", local_now_s);
    // print UTC now without fractional, and with numeric offset `-00:00`
    // instead of `Z`
    let utc_now = Utc
        .with_ymd_and_hms(
            utc_now.year(),
            utc_now.month(),
            utc_now.day(),
            utc_now.hour(),
            utc_now.minute(),
            utc_now.second(),
        )
        .unwrap()
        .with_timezone(&FIXEDOFFSET0);
    print_datetime_utc_dimmed(&utc_now, Some(color_choice));
    eprintln!();
    // print basic stats about the channel
    eprintln!("Channel receive ok     : {}", chan_recv_ok);
    eprintln!("Channel receive err    : {}", chan_recv_err);
    eprintln!("Threads spawned        : {}", thread_count);
    eprintln!("Thread spawn errors    : {}", thread_err_count);
    let run_time = finish_time.checked_duration_since(start_time);
    let run_time_w_summary = Instant::now().checked_duration_since(start_time);
    match (run_time, run_time_w_summary) {
        (Some(rt), Some(rts)) => {
            eprintln!("Program Run Time       : {:.3} (seconds) (including this summary {:.3})",
                rt.as_secs_f64(), rts.as_secs_f64());
        }
        _ => {
            eprintln!("Program Run Time       : unknown");
        }
    }
    eprintln!("Temporary files created: {}", named_temp_files_count);
    eprintln!("Temporary directory    : {}", temp_file_dir.display());
    if let Ok(path) = LOAD_LIBRARY_SYSTEMD_PATH.read() {
        let path_s: String = match &*path {
            Some(p) => p.clone(),
            None => String::from("not loaded"),
        };
        eprintln!("Path libsystemd        : {}", path_s);
    }
    eprintln!("Platform               : {}", CURRENT_PLATFORM);
    eprintln!("Allocator              : {}", allocator_chosen);
}

// TODO: [2023/04/05] move printing of `file size` from per-file "Processed:"
//       section to "About:" section. Having in the "Processed:" section is
//       confusing about what was actually read from storage (implies the
//       entire file was read, which is not true in most cases).

/// Print the file _About_ section (multiple lines).
#[allow(clippy::too_many_arguments)]
fn print_file_about(
    path: &FPath,
    modified_time: &DateTimeLOpt,
    file_processing_result: Option<&FileProcessingResultBlockZero>,
    filetype: &FileType,
    stack_size: usize,
    logmessagetype: &LogMessageType,
    summary_opt: &SummaryOpt,
    color: &Color,
    color_choice: &ColorChoice,
) {
    eprint!("File: ");
    // print path
    print_colored_stderr(
        *color,
        Some(*color_choice),
        fpath_to_prependpath(path).as_bytes()
    );
    eprintln!("\n{}About:", OPT_SUMMARY_PRINT_INDENT1);
    // XXX: experimentation revealed std::fs::Metadata::is_symlink to be unreliable on WSL Ubuntu
    let mut path1: &str = path.as_str();
    let mut subpath: &str = "";
    if filetype.is_archived() && path.contains(SUBPATH_SEP) {
        // only canonicalize the first part of the path,
        // e.g. `"path/to/file.tar"` from `"path/to/file.tar|inner/file.txt"`
        (path1, subpath) = path1.split_once(SUBPATH_SEP).unwrap_or((path.as_str(), ""));
    }
    if let Ok(pathb) = std::fs::canonicalize(path1) {
        if let Some(s) = pathb.to_str() {
            if s != path.as_str() {
                eprintln!("{}Resolved Path : {}", OPT_SUMMARY_PRINT_INDENT2, s);
            }
        }
    } else {
        de_err!("Unable to canonicalize path {:?}", path1);
    }
    if !subpath.is_empty() {
        eprintln!("{}Subpath       : {}", OPT_SUMMARY_PRINT_INDENT2, subpath);
    }
    if let Some(summary) = summary_opt {
        if let Some(path_ntf) = &summary.path_ntf {
            eprintln!("{}Temporary path: {}", OPT_SUMMARY_PRINT_INDENT2, path_ntf);
        }
    }
    // print other facts
    if let Some(dt) = modified_time {
        eprint!("{}Modified time : ", OPT_SUMMARY_PRINT_INDENT2);
        print_datetime_asis_utc_dimmed(dt, Some(*color_choice));
        eprintln!();
    }
    // if `FileProcessingResultBlockZero::FileErrEmpty` then print the error
    // and be done printing the summary for this file
    if let Some(result) = file_processing_result {
        if matches!(result, FileProcessingResultBlockZero::FileErrEmpty) {
            eprint!("{}Processing Err: ", OPT_SUMMARY_PRINT_INDENT2);
            print_colored_stderr(
                COLOR_ERROR,
                Some(*color_choice),
                format!("{}", result).as_bytes(),
            );
            eprintln!();
            return;
        }
    }
    eprintln!("{}Thread stack  : {} (bytes)", OPT_SUMMARY_PRINT_INDENT2, stack_size);
    // print filetype leadin
    eprint!("{}FileType      : ", OPT_SUMMARY_PRINT_INDENT2);
    // print the filetype basic info
    match filetype {
        FileType::Text { encoding_type: et, .. } => {
            eprint!("{} {}", filetype, et);
        }
        | FileType::Odl { archival_type: _ , odl_sub_type: ot} => {
            eprint!("{}", ot);
        }
        FileType::Asl { .. }
        | FileType::Aul { .. }
        | FileType::FixedStruct { .. }
        | FileType::Etl { .. }
        | FileType::Evtx { .. }
        | FileType::Journal { .. }
        | FileType::Unparsable
        => {
            eprint!("{}", filetype);
        }
    }
    // print the filetype archival type if applicable
    match filetype {
        FileType::Asl { archival_type: at }
        | FileType::Aul { archival_type: at, .. }
        | FileType::Etl { archival_type: at }
        | FileType::Evtx { archival_type: at }
        | FileType::FixedStruct { archival_type: at, .. }
        | FileType::Journal { archival_type: at }
        | FileType::Odl { archival_type: at , .. }
        | FileType::Text { archival_type: at, .. }
        => match at {
                FileTypeArchive::Normal => {}
                fta => {
                    eprint!(" ({})", fta);
                }
        }
        FileType::Unparsable => {
            debug_panic!("unexpected FileType::Unparsable");
        }
    }
    // print the descriptive pretty name
    eprintln!(" ({})", filetype.pretty_name());
    // print about FixedStruct types if applicable
    if let FileType::FixedStruct { archival_type: _, fixedstruct_type: fst } = filetype {
        eprintln!("{}FixedStructTyp: {:?}", OPT_SUMMARY_PRINT_INDENT2, fst);
    }
    // print log message type
    eprintln!("{}LogMessageType: {}", OPT_SUMMARY_PRINT_INDENT2, logmessagetype);
    // print the filetype archival type if applicable
    match filetype {
        FileType::Aul { archival_type: _, storage_type, detection } => {
            eprintln!("{}AUL Storage   : {:?}", OPT_SUMMARY_PRINT_INDENT2, storage_type);
            eprintln!("{}AUL Detection : {:?}", OPT_SUMMARY_PRINT_INDENT2, detection);
        },
        _ => {}
    }

    if let Some(summary) = summary_opt {
        match &summary.readerdata {
            SummaryReaderData::FixedStruct((_, summaryfixedstructreader)) => {
                if let Some(fst) = summaryfixedstructreader.fixedstructreader_fixedstructtype_opt {
                    eprintln!("{}Layout Type   : {:?}", OPT_SUMMARY_PRINT_INDENT2, fst);
                }
            }
            SummaryReaderData::Aul(summaryaulreader) => {
                eprintln!("{}Files ({}):", OPT_SUMMARY_PRINT_INDENT2, summaryaulreader.files_opened_by_path.len());
                for (file_, count) in &summaryaulreader.files_opened_by_path {
                    eprintln!("{}{} [{} open{}]", OPT_SUMMARY_PRINT_INDENT3, file_, count, if *count == 1 { "" } else { "s" });
                }
            }
            _ => {}
        }
    }

    // print `FileProcessingResult` if it was not okay
    if let Some(result) = file_processing_result {
        if !result.is_ok() {
            eprint!("{}Processing Err: ", OPT_SUMMARY_PRINT_INDENT2);
            let indent: String = OPT_SUMMARY_PRINT_INDENT2.to_string() + "                 ";
            // if the error message has newlines then indent it
            let s: String = format!("{}", result);
            let s: String = String::from(s.trim_end());
            let s: String = s.replace("\n", &format!("\n{}", indent));
            print_colored_stderr(
                COLOR_ERROR,
                Some(*color_choice),
                s.as_bytes(),
            );
            eprintln!();
        }
    }

    if let Some(summary) = summary_opt {
        if let SummaryReaderData::Aul(statistics) = &summary.readerdata {
            if !statistics.aulreader_warnings.is_empty() {
                eprintln!("{}Processing warnings ({}):", OPT_SUMMARY_PRINT_INDENT2, statistics.aulreader_warnings.len());
                for (path, warning) in &statistics.aulreader_warnings {
                    eprint!("{}{}: ", OPT_SUMMARY_PRINT_INDENT3, fpath_to_prependpath(path));
                    print_colored_stderr(
                        COLOR_ERROR,
                        Some(*color_choice),
                        warning.as_bytes(),
                    );
                    eprintln!();
                }
            }
        }
        if let SummaryReaderData::Odl(statistics) = &summary.readerdata {
            if !statistics.odlreader_warnings.is_empty() {
                eprintln!("{}Processing warnings ({}):", OPT_SUMMARY_PRINT_INDENT2, statistics.odlreader_warnings.len());
                for warning in &statistics.odlreader_warnings {
                    eprint!("{}", OPT_SUMMARY_PRINT_INDENT3);
                    print_colored_stderr(
                        COLOR_WARN,
                        Some(*color_choice),
                        warning.as_bytes(),
                    );
                    eprintln!();
                }
            }
        }
    }
}

/// print `value` normally if `predicate` returns `false`
/// else print `value` in color with the error color (stderr)
fn eprintln_display_color_error<T, F>(value: &T, predicate: F, color_choice: &ColorChoice)
    where
        F: Fn(&T) -> bool,
        T: fmt::Display,
{
    if ! predicate(value) {
        eprintln!("{}", value);
    } else {
        let data = format!("{}", value);
        print_colored_stderr(
            COLOR_ERROR,
            Some(*color_choice),
            data.as_bytes(),
        );
        eprintln!();
    }
}

/// print `value` normally if `errant` is `false`
/// else print `value` in color with the error color (stderr)
fn eprint_display_color_error<T>(value: &T, errant: bool, color_choice: &ColorChoice)
    where
        T: fmt::Display,
{
    if ! errant {
        eprint!("{}", value);
    } else {
        let data = format!("{}", value);
        print_colored_stderr(
            COLOR_ERROR,
            Some(*color_choice),
            data.as_bytes(),
        );
    }
}

/// print `value` if `predicate` returns `false`
/// else print `value` in color with the error color (stderr)
#[allow(dead_code)]
fn eprintln_debug_color_error<T, F>(value: &T, predicate: F, color_choice: &ColorChoice)
    where
        F: Fn(&T) -> bool,
        T: fmt::Debug,
{
    if ! predicate(value) {
        eprintln!("{:?}", value);
    } else {
        let data = format!("{:?}", value);
        print_colored_stderr(
            COLOR_ERROR,
            Some(*color_choice),
            data.as_bytes(),
        );
        eprintln!();
    }
}

/// print `value` normally if `predicate` returns `false`
/// else print `value` in color with the warning color
fn eprintln_display_color_warn<T, F>(value: &T, predicate: F, color_choice: &ColorChoice)
    where
        F: Fn(&T) -> bool,
        T: fmt::Display,
{
    if ! predicate(value) {
        eprintln!("{}", value);
    } else {
        let data = format!("{}", value);
        print_colored_stderr(
            COLOR_WARN,
            Some(*color_choice),
            data.as_bytes(),
        );
        eprintln!();
    }
}

/// Print the (optional) [`Summary`] (multiple lines) processed sections.
///
/// [`Summary`]: s4lib::readers::summary::Summary
fn print_summary_opt_processed(
    summary_opt: &SummaryOpt,
    color_choice: &ColorChoice,
) {
    let summary = match summary_opt {
        Some(summary) => summary,
        None => {
            eprintln!("{}Processed: None", OPT_SUMMARY_PRINT_INDENT1);
            return;
        }
    };
    if summary.readerdata.is_dummy() {
        // `Dummy` may occur for files without adequate read permissions
        // there will be no interested information in gathered statistics
        return;
    }
    let indent1 = OPT_SUMMARY_PRINT_INDENT1;
    let indent2 = OPT_SUMMARY_PRINT_INDENT2;
    eprintln!("{}Processed:", indent1);
    print_summary_opt_processed_summaryblockreader(
        summary,
        indent2,
    );
    match &summary.readerdata {
        // `Dummy` may occur for files without adequate read permissions
        SummaryReaderData::Dummy => return,
        SummaryReaderData::Syslog(
            (
                _summaryblockreader,
                summarylinereader,
                summarysyslinereader,
                _summarysyslogprocessor,
            ),
        ) => {
            eprintln!("{}Lines         : {}", indent2, summarylinereader.linereader_lines);
            eprintln!(
                "{}Line longest  : {} (bytes)",
                indent2, summarylinereader.linereader_line_longest_processed
            );
            eprintln!(
                "{}Lines high    : {}",
                indent2, summarylinereader.linereader_lines_stored_highest
            );
            eprintln!(
                "{}Line parts    : {}", indent2, summarylinereader.linereader_line_parts_created,
            );
            eprintln!("{}Syslines      : {}", indent2, summarysyslinereader.syslinereader_syslines);
            eprintln!(
                "{}Sysline longest: {} (bytes)",
                indent2, summarysyslinereader.syslinereader_sysline_longest
            );
            eprintln!(
                "{}Syslines high : {}",
                indent2, summarysyslinereader.syslinereader_syslines_stored_highest
            );
        }
        SummaryReaderData::FixedStruct((
            _summaryblockreader,
            summaryfixedstructreader,
        )) => {
            eprintln!("{}Entries       : {}", indent2, summaryfixedstructreader.fixedstructreader_utmp_entries);
            eprintln!("{}Entry size    : {} (bytes)",
                indent2, summaryfixedstructreader.fixedstructreader_fixedstruct_size
            );
            eprintln!("{}Entry hi-score: {}",
                indent2, summaryfixedstructreader.fixedstructreader_high_score
            );
            eprint!("{}first Entry   : ",
                indent2,
            );
            eprintln!("@{:?}", summaryfixedstructreader.fixedstructreader_first_entry_fileoffset);
            eprintln!(
                "{}Entry high    : {}",
                indent2, summaryfixedstructreader.fixedstructreader_utmp_entries_max,
            );
            eprintln!(
                "{}peak map size : {}",
                indent2, summaryfixedstructreader.fixedstructreader_map_tvpair_fo_max_len
            );
        }
        SummaryReaderData::Asl(summaryaslreader) => {
            eprintln!(
                "{}File size          : {1} (0x{1:X}) (bytes)",
                indent2, summaryaslreader.aslreader_filesz,
            );
            eprintln!("{}Events processed   : {}", indent2, summaryaslreader.aslreader_events_processed);
            eprintln!("{}Events accepted    : {}", indent2, summaryaslreader.aslreader_events_accepted);
        }
        SummaryReaderData::Etl(summaryetlreader) => {
            eprintln!(
                "{}File size          : {1} (0x{1:X}) (bytes)",
                indent2, summaryetlreader.etlreader_filesz,
            );
            eprintln!("{}Session name       : {:?}", indent2, summaryetlreader.etlreader_session_name);
            eprintln!("{}Buffers read       : {}", indent2, summaryetlreader.etlreader_buffers_read);
            eprintln!("{}Buffers compressed : {}", indent2, summaryetlreader.etlreader_buffers_compressed);
            eprintln!("{}Events processed   : {}", indent2, summaryetlreader.etlreader_events_processed);
            eprintln!("{}Events accepted    : {}", indent2, summaryetlreader.etlreader_events_accepted);
            eprintln!("{}Events TraceLogging: {}", indent2, summaryetlreader.etlreader_events_tracelogging);
            eprintln!("{}Events kernel      : {}", indent2, summaryetlreader.etlreader_events_kernel);
            eprintln!("{}Events undecoded   : {}", indent2, summaryetlreader.etlreader_events_undecoded);
            eprint!("{}Records skipped    : ", indent2);
            eprintln_display_color_error(
                &summaryetlreader.etlreader_records_skipped,
                |n| *n != 0,
                color_choice,
            );
            if let Some(dt) = summaryetlreader.etlreader_datetime_first_processed {
                eprint!("{}Datetime first     : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            if let Some(dt) = summaryetlreader.etlreader_datetime_last_processed {
                eprint!("{}Datetime last      : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            eprint!("{}Out of order       : ", indent2);
            eprintln_display_color_error(
                &summaryetlreader.etlreader_out_of_order,
                |n| *n != 0,
                color_choice,
            );
            if let Some(duration) = summaryetlreader.etlreader_out_of_order_max {
                eprintln!("{}Out of order max   : {}", indent2, seconds_to_dhmsm(duration));
            }
            return;
        }
        SummaryReaderData::Aul(stats) => {
            eprintln!("{indent2}Records processed             : {}", stats.records_processed);
            eprintln!("{indent2}Records accepted              : {}", stats.records_accepted);
            eprintln!("{indent2}Records failed                : {}", stats.records_failed);
            eprintln!("{indent2}Records incomplete            : {}", stats.records_incomplete);
            eprintln!("{indent2}Records skipped no calibration: {}", stats.records_skipped_no_calibration);
            eprintln!("{indent2}Records oversize hold max     : {}", stats.records_oversize_hold_max);
            eprintln!("{indent2}Records oversize total        : {}", stats.records_oversize_total);
            eprintln!("{indent2}Records oversize unfound hi   : {}", stats.records_oversize_unfound_hi);
            eprintln!("{indent2}Records oversize retained hi  : {}", stats.records_oversize_retained_hi);
            eprintln!("{indent2}Records oversize unfound      : {}", stats.records_oversize_unfound);
            eprintln!("{indent2}Files opened             : {}", stats.files_opened);
            eprint!("{indent2}Out of order             : ");
            eprintln_display_color_error(
                &stats.out_of_order,
                |n| *n != 0,
                color_choice,
            );
            if let Some(duration) = summary.datetime_out_of_order_max() {
                eprintln!("{indent2}Out of order max         : {}", seconds_to_dhmsm(duration));
            }
            if let Some(dt) = stats.datetime_first_processed {
                eprint!("{indent2}Datetime first           : ");
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            if let Some(dt) = stats.datetime_last_processed {
                eprint!("{indent2}Datetime last            : ");
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            return;
        }
        SummaryReaderData::Odl(stats) => {
            eprintln!("{}File size          : {}", indent2, stats.odlreader_filesz);
            eprintln!("{}ODL version        : {}", indent2, stats.odlreader_version);
            eprintln!("{}Internal gzip      : {}", indent2, stats.odlreader_compressed);
            eprintln!("{}Decoding data avail?    : {}", indent2, stats.odlreader_decoding_data_available);
            eprintln!("{}Supplementary files used: {}", indent2, stats.odlreader_supplementary_files_used.len());
            for path in &stats.odlreader_supplementary_files_used {
                eprintln!("{}  {}", indent2, fpath_to_prependpath(path));
            }
            eprintln!("{}Supplementary files not available: {}", indent2, stats.odlreader_supplementary_files_notfound.len());
            eprintln!("{}Events processed   : {}", indent2, stats.odlreader_events_processed);
            eprintln!("{}Events accepted    : {}", indent2, stats.odlreader_events_accepted);
            eprintln!("{}Events undecoded   : {}", indent2, stats.odlreader_events_undecoded);
            eprintln!("{}Decoding failures  : {}", indent2, stats.odlreader_decoding_failures);
            eprintln!("{}Records skipped    : {}", indent2, stats.odlreader_records_skipped);
            eprintln!("{}Out of order       : {}", indent2, stats.odlreader_out_of_order);
            if let Some(duration) = stats.odlreader_out_of_order_max {
                eprintln!("{}Out of order max   : {}", indent2, seconds_to_dhmsm(duration));
            }
            if let Some(dt) = stats.odlreader_datetime_first_processed {
                eprint!("{}Datetime First     : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            if let Some(dt) = stats.odlreader_datetime_last_processed {
                eprint!("{}Datetime Last      : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            return;
        }
        SummaryReaderData::Evtx(summaryevtxreader) => {
            eprintln!(
                "{}File size          : {1} (0x{1:X}) (bytes)",
                indent2, summaryevtxreader.evtxreader_filesz,
            );
            // TODO: [2023/04/05] add `sourced` size. Requires additional
            //       tracking in `EvtxReader` (small `EvtxReader` refactor)
            //       and `SummaryEvtxReader`.
            eprintln!("{}Events processed   : {}", indent2, summaryevtxreader.evtxreader_events_processed);
            eprintln!("{}Events accepted    : {}", indent2, summaryevtxreader.evtxreader_events_accepted);
            if let Some(dt) = summaryevtxreader.evtxreader_datetime_first_processed {
                eprint!("{}Datetime first     : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            if let Some(dt) = summaryevtxreader.evtxreader_datetime_last_processed {
                eprint!("{}Datetime last      : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            eprint!("{}Out of order       : ", indent2);
            eprintln_display_color_error(
                &summaryevtxreader.evtxreader_out_of_order,
                |n| *n != 0,
                color_choice,
            );
            if let Some(duration) = summaryevtxreader.evtxreader_out_of_order_max {
                eprintln!("{}Out of order max   : {}", indent2, seconds_to_dhmsm(duration));
            }
            // for evtx files, nothing left to print about it so return
            return;
        }
        SummaryReaderData::Journal(summaryjournalreader) => {
            eprintln!(
                "{}File size     : {1} (0x{1:X}) (bytes)",
                indent2, summaryjournalreader.journalreader_filesz,
            );
            eprintln!(
                "{}Journal events: {}",
                indent2, summaryjournalreader.journalreader_events_processed,
            );
            eprintln!(
                "{}lib. API calls: {}",
                indent2, summaryjournalreader.journalreader_api_calls,
            );
            // print API call errors. If there are any, print in red.
            eprint!("{}API errors    : ", indent2);
            eprintln_display_color_error(
                &summaryjournalreader.journalreader_api_call_errors,
                |n| *n != 0,
                color_choice,
            );
            if let Some(dt) = summaryjournalreader.journalreader_datetime_first_processed {
                eprint!("{}Datetime first: ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            if let Some(dt) = summaryjournalreader.journalreader_datetime_last_processed {
                eprint!("{}Datetime last : ", indent2);
                print_datetime_asis_utc_dimmed(&dt, Some(*color_choice));
                eprintln!();
            }
            // print journal events out of chronological order
            eprint!("{}Out of order  : ", indent2);
            eprintln_display_color_error(
                &summaryjournalreader.journalreader_out_of_order,
                |n| *n != 0,
                color_choice,
            );
            if let Some(duration) = summaryjournalreader.journalreader_out_of_order_max {
                eprintln!("{}Out of order max: {}", indent2, seconds_to_dhmsm(duration));
            }
            return;
        }
    }

    // print datetime first processed
    let dt_first = summary.datetime_first_processed();
    if let Some(dt_first_) = dt_first {
        eprint!("{}Datetime first: ", indent2);
        print_datetime_asis_utc_dimmed(dt_first_, Some(*color_choice));
        eprintln!();
    }
    // print datetime last processed
    let dt_last = summary.datetime_last_processed();
    if let Some(dt_last_) = dt_last {
        eprint!("{}Datetime last : ", indent2);
        print_datetime_asis_utc_dimmed(dt_last_, Some(*color_choice));
        eprintln!();
    }
    // assert that both are None or both are Some
    debug_assert!((dt_first.is_none() && dt_last.is_none()) || (dt_first.is_some() && dt_last.is_some()),
        "summary datetimes are not both None or both Some: first={:?} last={:?}",
        dt_first, dt_last
    );
    // print datetimes out of order
    let dt_out_of_order = summary.datetime_out_of_order();
    eprint!("{}out of order  : ", indent2);
    eprintln_display_color_error(&dt_out_of_order, |n| *n != 0, color_choice);
    if let Some(duration) = summary.datetime_out_of_order_max() {
        eprintln!("{}out of order max: {}", indent2, seconds_to_dhmsm(duration));
    }

    // print datetime regex patterns
    match &summary.readerdata {
        SummaryReaderData::Syslog((
            _summaryblockreader,
            _summarylinereader,
            summarysyslinereader,
            summarysyslogprocessor,
        )) => {
            if !summarysyslinereader.syslinereader_patterns.is_empty()
            {
                eprintln!("{}Parsers:", OPT_SUMMARY_PRINT_INDENT1);
            }
            for patt in summarysyslinereader
                .syslinereader_patterns
                .iter()
            {
                let dtpd: &DateTimeParseInstr = &DATETIME_PARSE_DATAS[*patt.0];
                eprintln!(
                    "{}@[{}] regex #{} (count {}), uses {} {:?}",
                    indent2, dtpd.regex_id, dtpd._counter, patt.0, patt.1, dtpd
                );
            }
            if let Some(year) = summarysyslogprocessor.syslogprocessor_missing_year {
                eprintln!(
                    "{}datetime format missing year; estimated year of last sysline {:?}",
                    OPT_SUMMARY_PRINT_INDENT3, year
                );
            }
            if let Some(year) = summarysyslogprocessor.leap_day_year_from_mtime {
                eprintln!(
                    "{}estimated February 29 year: {} (later leap day was more than 25 hours after file modification time)",
                    OPT_SUMMARY_PRINT_INDENT3, year
                );
            }
        }
        _ => {}
    }
}

/// Helper to `print_summary_opt_processed`
fn print_summary_opt_processed_summaryblockreader(
    summary: &Summary,
    indent: &str,
) {
    if summary.readerdata.is_dummy() {
        return;
    }
    let summaryblockreader = match summary.blockreader() {
        Some(summaryblockreader) => summaryblockreader,
        None => {
            return;
        }
    };
    let filetype: FileType = match summary.filetype {
        Some(ft) => ft,
        None => {
            debug_panic!("summary.filetype is None");
            return;
        }
    };
    debug_assert!(!filetype.is_evtx());
    debug_assert!(!filetype.is_journal());
    match filetype {
        FileType::FixedStruct{ archival_type: FileTypeArchive::Normal, fixedstruct_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Normal, encoding_type: _ }
        => {
            eprintln!(
                "{}File size     : {1} (0x{1:X}) (bytes)",
                indent, summaryblockreader.blockreader_filesz
            );
        }
        FileType::FixedStruct{ archival_type: FileTypeArchive::Tar | FileTypeArchive::Zip, fixedstruct_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Tar | FileTypeArchive::Zip, encoding_type: _ }
        => {
            eprintln!(
                "{}file size archive   : {1} (0x{1:X}) (bytes)",
                indent, summaryblockreader.blockreader_filesz
            );
            eprintln!(
                "{}file size unarchived: {1} (0x{1:X}) (bytes)",
                indent, summaryblockreader.blockreader_filesz_actual
            );
        }
        FileType::FixedStruct{ archival_type: FileTypeArchive::Bz2, fixedstruct_type: _ }
        | FileType::FixedStruct{ archival_type: FileTypeArchive::Gz, fixedstruct_type: _ }
        | FileType::FixedStruct{ archival_type: FileTypeArchive::Lz4, fixedstruct_type: _ }
        | FileType::FixedStruct{ archival_type: FileTypeArchive::Xz, fixedstruct_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Bz2, encoding_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Gz, encoding_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Lz4, encoding_type: _ }
        | FileType::Text{ archival_type: FileTypeArchive::Xz, encoding_type: _ }
        => {
            eprintln!(
                "{}file size compressed  : {1} (0x{1:X}) (bytes)",
                indent, summaryblockreader.blockreader_filesz
            );
            eprintln!(
                "{}file size uncompressed: {1} (0x{1:X}) (bytes)",
                indent, summaryblockreader.blockreader_filesz_actual
            );
        }
        FileType::Asl{..}
        | FileType::Aul { .. }
        | FileType::Etl{..}
        | FileType::Evtx{..}
        | FileType::Journal{..}
        | FileType::Odl { .. }
        | FileType::Unparsable
        => {
            debug_panic!("unexpected filetype {:?}", summary.filetype);
            eprintln!("{}unsupported filetype: {:?}", indent, summary.filetype);
            return;
        }
    }
    // TODO: [2023/04/05] add `sourced` count. Requires additional
    //       tracking in `BlockReader`.
    //       i.e. bytes read from storage.
    eprintln!("{}bytes         : {1} (0x{1:X})", indent, summaryblockreader.blockreader_bytes);
    // TODO: [2024/05/05] `bytes total` repeats `file size` printed above.
    //       Remove it entirely.
    eprintln!("{}bytes total   : {1} (0x{1:X})", indent, summaryblockreader.blockreader_bytes_total);
    eprintln!("{}Block size    : {1} (0x{1:X})", indent, summaryblockreader.blockreader_blocksz);
    eprintln!("{}Blocks        : {}", indent, summaryblockreader.blockreader_blocks);
    let bytes_total: Count =
        summaryblockreader.blockreader_blocks_total
        * (summaryblockreader.blockreader_blocksz as Count);
    eprintln!(
        "{}Blocks total  : {} ({} bytes)",
        indent, summaryblockreader.blockreader_blocks_total, bytes_total,
    );
    let bytes_high: Count =
        (summaryblockreader.blockreader_blocks_highest as Count)
        * (summaryblockreader.blockreader_blocksz as Count);
    eprintln!(
        "{}Blocks high   : {} ({} bytes)",
        indent, summaryblockreader.blockreader_blocks_highest, bytes_high,
    );
}

/// Print the (optional) `SummaryPrinted` section for one file.
pub fn print_summary_opt_printed(
    summary_print_opt: &SummaryPrintedOpt,
    summary_opt: &SummaryOpt,
    color_choice: &ColorChoice,
) {
    match summary_print_opt {
        Some(summary_print) => {
            summary_print.print_colored_stderr(
                Some(*color_choice),
                summary_opt,
                OPT_SUMMARY_PRINT_INDENT1,
                OPT_SUMMARY_PRINT_INDENT2,
            );
        }
        None => {
            SummaryPrinted::default().print_colored_stderr(
                Some(*color_choice),
                summary_opt,
                OPT_SUMMARY_PRINT_INDENT1,
                OPT_SUMMARY_PRINT_INDENT2,
            );
        }
    }
}

/// create percentage of `a` to `a + b`
fn percent64(
    a: &u64,
    b: &u64,
) -> f64 {
    let den = (*a as f64) + (*b as f64);
    if den == 0.0 {
        return 0.0;
    }
    ((*a as f64) / den) * 100.0
}

const WIDEP: usize = 4;

fn print_cache_stats_summaryblockreader(
    summaryblockreader: &SummaryBlockReader,
    color_choice: &ColorChoice,
    indent: &str,
    wide: usize,
) {
    // BlockReader::_read_blocks
    let mut percent = percent64(&summaryblockreader.blockreader_read_blocks_hit, &summaryblockreader.blockreader_read_blocks_miss);
    eprint!(
        "{}storage: BlockReader::read_block() blocks                    : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summaryblockreader.blockreader_read_blocks_hit,
        summaryblockreader.blockreader_read_blocks_miss,
        percent,
        summaryblockreader.blockreader_read_blocks_put,
        wide = wide,
        widep = WIDEP,
    );
    // append the rereads count, colorize if greater than 0
    let rereads = summaryblockreader.blockreader_read_blocks_reread_error;
    eprintln_display_color_error(
        &format!(" (rereads {})", rereads),
        |_| rereads > 0,
        color_choice,
    );
    // BlockReader::_read_blocks_cache
    percent = percent64(
        &summaryblockreader.blockreader_read_block_lru_cache_hit,
        &summaryblockreader.blockreader_read_block_lru_cache_miss,
    );
    eprintln!(
        "{}caching: BlockReader::read_block() LRU cache                 : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summaryblockreader.blockreader_read_block_lru_cache_hit,
        summaryblockreader.blockreader_read_block_lru_cache_miss,
        percent,
        summaryblockreader.blockreader_read_block_lru_cache_put,
        wide = wide,
        widep = WIDEP,
    );
}

fn print_cache_stats_summarylinereader(
    summarylinereader: &SummaryLineReader,
    indent: &str,
    wide: usize,
) {
    // LineReader::_lines
    let mut percent = percent64(&summarylinereader.linereader_lines_hits, &summarylinereader.linereader_lines_miss);
    eprintln!(
        "{}storage: LineReader::find_line() lines                       : hit {:wide$}, miss {:wide$}, {:widep$.1}%",
        indent,
        summarylinereader.linereader_lines_hits,
        summarylinereader.linereader_lines_miss,
        percent,
        wide = wide,
        widep = WIDEP,
    );
    // LineReader::_find_line_lru_cache
    percent =
        percent64(&summarylinereader.linereader_find_line_lru_cache_hit, &summarylinereader.linereader_find_line_lru_cache_miss);
    eprintln!(
        "{}caching: LineReader::find_line() LRU cache                   : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summarylinereader.linereader_find_line_lru_cache_hit,
        summarylinereader.linereader_find_line_lru_cache_miss,
        percent,
        summarylinereader.linereader_find_line_lru_cache_put,
        wide = wide,
        widep = WIDEP,
    );
}

/// Print information about caching and optimizations for
/// `SummarySyslineReader`.
fn print_cache_stats_summarysyslinereader(
    summarysyslinereader: &SummarySyslineReader,
    indent: &str,
    wide: usize,
) {
    // SyslineReader
    // SyslineReader::get_boxptrs
    eprintln!(
        "{}copying: SyslineReader::get_boxptrs()                        : sgl {:wide$}, dbl  {:wide$}, mult {:wide$}",
        indent,
        summarysyslinereader.syslinereader_get_boxptrs_singleptr,
        summarysyslinereader.syslinereader_get_boxptrs_doubleptr,
        summarysyslinereader.syslinereader_get_boxptrs_multiptr,
        wide = wide,
    );
    // SyslineReader::syslines
    let mut percent = percent64(&summarysyslinereader.syslinereader_syslines_hit, &summarysyslinereader.syslinereader_syslines_miss);
    eprintln!(
        "{}storage: SyslineReader::find_sysline() syslines              : hit {:wide$}, miss {:wide$}, {:widep$.1}%",
        indent,
        summarysyslinereader.syslinereader_syslines_hit,
        summarysyslinereader.syslinereader_syslines_miss,
        percent,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::_syslines_by_range
    percent =
        percent64(&summarysyslinereader.syslinereader_syslines_by_range_hit, &summarysyslinereader.syslinereader_syslines_by_range_miss);
    eprintln!(
        "{}caching: SyslineReader::find_sysline() syslines_by_range_map : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summarysyslinereader.syslinereader_syslines_by_range_hit,
        summarysyslinereader.syslinereader_syslines_by_range_miss,
        percent,
        summarysyslinereader.syslinereader_syslines_by_range_put,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::_find_sysline_lru_cache
    percent = percent64(
        &summarysyslinereader.syslinereader_find_sysline_lru_cache_hit,
        &summarysyslinereader.syslinereader_find_sysline_lru_cache_miss,
    );
    eprintln!(
        "{}caching: SyslineReader::find_sysline() LRU cache             : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summarysyslinereader.syslinereader_find_sysline_lru_cache_hit,
        summarysyslinereader.syslinereader_find_sysline_lru_cache_miss,
        percent,
        summarysyslinereader.syslinereader_find_sysline_lru_cache_put,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::_parse_datetime_in_line_lru_cache
    percent = percent64(
        &summarysyslinereader.syslinereader_parse_datetime_in_line_lru_cache_hit,
        &summarysyslinereader.syslinereader_parse_datetime_in_line_lru_cache_miss,
    );
    eprintln!(
        "{}caching: SyslineReader::parse_datetime_in_line() LRU cache   : hit {:wide$}, miss {:wide$}, {:widep$.1}%, put {:wide$}",
        indent,
        summarysyslinereader.syslinereader_parse_datetime_in_line_lru_cache_hit,
        summarysyslinereader.syslinereader_parse_datetime_in_line_lru_cache_miss,
        percent,
        summarysyslinereader.syslinereader_parse_datetime_in_line_lru_cache_put,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::ezcheck12
    percent = percent64(
        &summarysyslinereader.syslinereader_ezcheck12_hit,
        &summarysyslinereader.syslinereader_ezcheck12_miss,
    );
    eprintln!(
        "{}optimize:SyslineReader::ezcheck12                            : hit {:wide$}, miss {:wide$}, {:widep$.1}%, largest skipped {}",
        indent,
        summarysyslinereader.syslinereader_ezcheck12_hit,
        summarysyslinereader.syslinereader_ezcheck12_miss,
        percent,
        summarysyslinereader.syslinereader_ezcheck12_hit_max,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::ezcheckd2
    percent = percent64(
        &summarysyslinereader.syslinereader_ezcheckd2_hit,
        &summarysyslinereader.syslinereader_ezcheckd2_miss,
    );
    eprintln!(
        "{}optimize:SyslineReader::ezcheckd2                            : hit {:wide$}, miss {:wide$}, {:widep$.1}%, largest skipped {}",
        indent,
        summarysyslinereader.syslinereader_ezcheckd2_hit,
        summarysyslinereader.syslinereader_ezcheckd2_miss,
        percent,
        summarysyslinereader.syslinereader_ezcheckd2_hit_max,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::ezcheck12d2
    percent = percent64(
        &summarysyslinereader.syslinereader_ezcheck12d2_hit,
        &summarysyslinereader.syslinereader_ezcheck12d2_miss,
    );
    eprintln!(
        "{}optimize:SyslineReader::ezcheck12d2                          : hit {:wide$}, miss {:wide$}, {:widep$.1}%, largest skipped {}",
        indent,
        summarysyslinereader.syslinereader_ezcheck12d2_hit,
        summarysyslinereader.syslinereader_ezcheck12d2_miss,
        percent,
        summarysyslinereader.syslinereader_ezcheck12d2_hit_max,
        wide = wide,
        widep = WIDEP,
    );
    // SyslineReader::regex_captures_attempted
    let rc_diff: Count = if summarysyslinereader.syslinereader_regex_captures_attempted >= summarysyslinereader.syslinereader_regex_captures_matched {
        summarysyslinereader.syslinereader_regex_captures_attempted.saturating_sub(summarysyslinereader.syslinereader_regex_captures_matched)
    } else {
        0
    };
    eprintln!(
        "{}process: regex captures                                      : hit {:wide$}, miss {:wide$}",
        indent,
        summarysyslinereader.syslinereader_regex_captures_matched,  
        rc_diff,
    );
}

/// Print information about caching and optimizations for
/// `SummaryFixedStructReader`.
fn print_cache_stats_summaryfixedstructreader(
    summaryfixedstructreader: &SummaryFixedStructReader,
    indent: &str,
    wide: usize,
) {
    let percent = percent64(
        &summaryfixedstructreader.fixedstructreader_utmp_entries_hit,
        &summaryfixedstructreader.fixedstructreader_utmp_entries_miss,
    );
    eprintln!(
        "{}storage: FixedStructReader::find_entry()                     : hit {:wide$}, miss {:wide$}, {:widep$.1}%",
        indent,
        summaryfixedstructreader.fixedstructreader_utmp_entries_hit,
        summaryfixedstructreader.fixedstructreader_utmp_entries_miss,
        percent,
        wide = wide,
        widep = WIDEP,
    );
}

/// Print the various (optional) `Summary` caching and storage statistics
/// (multiple lines).
fn print_cache_stats(
    summary_opt: &SummaryOpt,
    color_choice: &ColorChoice,
) {
    if summary_opt.is_none() {
        return;
    }
    let summary: &Summary = match summary_opt.as_ref() {
        Some(summary_) => summary_,
        None => {
            e_err!("unexpected None from match summary_opt");
            return;
        }
    };
    // `Dummy` may occur for files without adequate read permissions
    if summary.readerdata.is_dummy() {
        return;
    }
    let wide: usize = summary
        .max_hit_miss()
        .to_string()
        .len();
    match &summary.readerdata {
        SummaryReaderData::Syslog((
            summaryblockreader,
            summarylinereader,
            summarysyslinereader,
            _summarysyslogprocessor,
        )) => {
            eprintln!("{}Processing stores:", OPT_SUMMARY_PRINT_INDENT1);
            print_cache_stats_summaryblockreader(
                summaryblockreader,
                color_choice,
                OPT_SUMMARY_PRINT_INDENT2,
                wide,
            );
            print_cache_stats_summarylinereader(
                summarylinereader,
                OPT_SUMMARY_PRINT_INDENT2,
                wide,
            );
            print_cache_stats_summarysyslinereader(
                summarysyslinereader,
                OPT_SUMMARY_PRINT_INDENT2,
                wide,
            );
        }
        SummaryReaderData::FixedStruct((
            summaryblockreader,
            summaryfixedstructreader,
        )) => {
            eprintln!("{}Processing stores:", OPT_SUMMARY_PRINT_INDENT1);
            print_cache_stats_summaryfixedstructreader(
                summaryfixedstructreader,
                OPT_SUMMARY_PRINT_INDENT2,
                wide,
            );
            print_cache_stats_summaryblockreader(
                summaryblockreader,
                color_choice,
                OPT_SUMMARY_PRINT_INDENT2,
                wide,
            );
        }
        SummaryReaderData::Etl(_summaryetlreader) => {}
        SummaryReaderData::Odl(_) => {}
        SummaryReaderData::Evtx(_summaryevtxreader) => {}
        SummaryReaderData::Journal(_summaryjournalreader) => {}
        SummaryReaderData::Asl(_) => {}
        SummaryReaderData::Aul(_) => {}
        SummaryReaderData::Dummy => panic!("Unexpected SummaryReaderData::Dummy"),
    }
}

/// Print the (optional) various `Summary` drop error statistics
/// (multiple lines).
fn print_drop_stats(summary_opt: &SummaryOpt) {
    let summary: &Summary = match summary_opt {
        Some(summary) => summary,
        None => {
            de_wrn!("summary_opt is None");

            return;
        }
    };
    if summary.readerdata.is_dummy() {
        de_wrn!("summary.readerdata.is_dummy()");

        return;
    }
    // force early return for Evtx or Journal
    // the `EvtxReader` and `JournalReader` do not use `BlockReader`
    match summary.filetype {
        None => debug_panic!("unexpected None for summary.filetype"),
        Some(filetype_) => match filetype_ {
            FileType::Asl { .. }
            | FileType::Aul { .. }
            | FileType::Etl { .. }
            | FileType::Evtx { .. }
            | FileType::Journal { .. }
            | FileType::Odl { .. } => {
                return;
            }
            FileType::FixedStruct { .. }
            | FileType::Text { .. } => {}
            FileType::Unparsable => {
                debug_panic!("unexpected Unparsable for summary.filetype");
            }
        },
    }
    eprintln!("{}Processing Drops:", OPT_SUMMARY_PRINT_INDENT1);
    let wide: usize = summary
        .max_drop()
        .to_string()
        .len();
    if let Some(summaryblockreader) = summary.blockreader() {
        eprintln!(
            "{}streaming: BlockReader::drop_block()      : Ok {:wide$}, Err {:wide$}",
            OPT_SUMMARY_PRINT_INDENT2,
            summaryblockreader.blockreader_blocks_dropped_ok,
                summaryblockreader.blockreader_blocks_dropped_err,
                wide = wide,
            );
    }
    match &summary.readerdata {
        SummaryReaderData::Syslog((
            _summaryblockreader,
            summarylinereader,
            summarysyslinereader,
            _summarysyslogreader,
        )) => {
            eprintln!(
                "{}streaming: LineReader::drop_line()        : Ok {:wide$}, Err {:wide$}",
                OPT_SUMMARY_PRINT_INDENT2,
                summarylinereader.linereader_drop_line_ok,
                summarylinereader.linereader_drop_line_errors,
                wide = wide,
            );
            eprintln!(
                "{}streaming: SyslineReader::drop_sysline()  : Ok {:wide$}, Err {:wide$}",
                OPT_SUMMARY_PRINT_INDENT2,
                summarysyslinereader.syslinereader_drop_sysline_ok,
                summarysyslinereader.syslinereader_drop_sysline_errors,
                wide = wide,
            );
        }
        SummaryReaderData::FixedStruct(
            (
                _summaryblockreader,
                summaryfixedstructreader,
            )
        ) => {
            eprintln!(
                "{}streaming: FixedStructReader::drop_entry(): Ok {:wide$}, Err {:wide$}",
                OPT_SUMMARY_PRINT_INDENT2,
                summaryfixedstructreader.fixedstructreader_drop_entry_ok,
                summaryfixedstructreader.fixedstructreader_drop_entry_errors,
                wide = wide,
            );
        }
        SummaryReaderData::Etl(..) => debug_panic!("Unexpected SummaryReaderData::Etl"),
        SummaryReaderData::Odl(..) => debug_panic!("Unexpected SummaryReaderData::Odl"),
        SummaryReaderData::Evtx(..) => debug_panic!("Unexpected SummaryReaderData::Evtx"),
        SummaryReaderData::Journal(..) => debug_panic!("Unexpected SummaryReaderData::Journal"),
        SummaryReaderData::Asl(..) => debug_panic!("Unexpected SummaryReaderData::Asl"),
        SummaryReaderData::Aul(..) => debug_panic!("Unexpected SummaryReaderData::Aul"),
        SummaryReaderData::Dummy => debug_panic!("Unexpected SummaryReaderData::Dummy"),
    }
}

/// Print the [`Summary.error`], if any (one line).
///
/// [`Summary.error`]: s4lib::readers::summary::Summary
fn print_error_summary(
    summary_opt: &SummaryOpt,
    color_choice: &ColorChoice,
) {
    if let Some(summary_) = summary_opt.as_ref() {
        if let Some(err_string) = &summary_.error {
            eprint!("{}Error:", OPT_SUMMARY_PRINT_INDENT1);
            if err_string.contains("\n") {
                eprintln!();
            } else {
                eprint!(" ");
            }
            #[allow(clippy::single_match)]
            print_colored_stderr(
                COLOR_ERROR,
                Some(*color_choice),
                err_string.as_bytes(),
            );
            eprintln!();
        }
    }
}

/// For one file, print the (optional) `Summary` and (optional) `SummaryPrinted`
/// (multiple lines).
#[allow(clippy::too_many_arguments)]
fn print_file_summary(
    path: &FPath,
    modified_time: &DateTimeLOpt,
    file_processing_result: Option<&FileProcessingResultBlockZero>,
    filetype: &FileType,
    stack_size: usize,
    logmessagetype: &LogMessageType,
    summary_opt: &SummaryOpt,
    summary_print_opt: &SummaryPrintedOpt,
    color: &Color,
    color_choice: &ColorChoice,
) {
    eprintln!();

    print_file_about(
        path,
        modified_time,
        file_processing_result,
        filetype,
        stack_size,
        logmessagetype,
        summary_opt,
        color,
        color_choice,
    );
    // do not print any summary numbers for empty files (they should all be zero)
    if let Some(result) = file_processing_result {
        match result {
            FileProcessingResultBlockZero::FileErrEmpty => {
                return;
            }
            FileProcessingResultBlockZero::FileErrStub => {
                debug_panic!("result is FileErrStub");
                return;
            }
            _ => {}
        }
    }
    print_summary_opt_printed(summary_print_opt, summary_opt, color_choice);
    print_summary_opt_processed(summary_opt, color_choice);
    if OPT_SUMMARY_PRINT_CACHE_STATS {
        print_cache_stats(summary_opt, color_choice);
    }
    if OPT_SUMMARY_PRINT_DROP_STATS {
        print_drop_stats(summary_opt);
    }
    print_error_summary(summary_opt, color_choice);
}

/// Printing for CLI option `--summary`. Print each files'
/// [`Summary`] and [`SummaryPrinted`].
///
/// Helper function to function `processing_loop`.
#[allow(clippy::too_many_arguments)]
fn print_all_files_summaries(
    map_pathid_path: &MapPathIdToFPath,
    map_pathid_modifiedtime: &MapPathIdToModifiedTime,
    map_pathid_file_processing_result: &MapPathIdToFileProcessingResultBlockZero,
    map_pathid_filetype: &MapPathIdToFileType,
    map_pathid_stacksize: &MapPathIdToStackSize,
    map_pathid_logmessagetype: &MapPathIdToLogMessageType,
    map_pathid_color: &MapPathIdToColor,
    map_pathid_summary: &mut MapPathIdSummary,
    map_pathid_sumpr: &mut MapPathIdSummaryPrint,
    color_choice: &ColorChoice,
    color_default: &Color,
) {
    if map_pathid_path.is_empty() {
        return;
    }
    eprintln!("\nFiles:");
    for (pathid, path) in map_pathid_path.iter() {
        let color: &Color = map_pathid_color
            .get(pathid)
            .unwrap_or_else(
                || {
                    debug_panic!("color not found for PathID {:?} (path {:?})", pathid, path);

                   color_default
                }
            );
        let modified_time: &DateTimeLOpt = map_pathid_modifiedtime.get(pathid)
            .unwrap_or_else(
                || {
                    debug_panic!("modified_time not found for PathID {:?} (path {:?})", pathid, path);

                    &DateTimeLOpt::None
                }
            );
        let file_processing_result = map_pathid_file_processing_result.get(pathid);
        let filetype: &FileType = map_pathid_filetype
            .get(pathid)
            .unwrap_or_else(
                || {
                    debug_panic!("filetype not found for PathID {:?} (path {:?})", pathid, path);

                    &FileType::Unparsable
                }
            );
        let stack_size: usize = *map_pathid_stacksize.get(pathid).unwrap_or_else(
                || {
                    debug_panic!("stack_size not found for PathID {:?} (path {:?})", pathid, path);

                    &0
                }
            );
        let logmessagetype: &LogMessageType = map_pathid_logmessagetype
            .get(pathid)
            .unwrap_or_else(
                || {
                    debug_panic!("logmessagetype not found for PathID {:?} (path {:?})", pathid, path);

                    &LogMessageType::Sysline
                }
            );
        let summary_opt: SummaryOpt = map_pathid_summary.remove(pathid);
        if summary_opt.is_none() {
            debug_panic!("summary_opt is None for PathID {:?} (path {:?})", pathid, path);
        }
        let summary_print_opt: SummaryPrintedOpt = map_pathid_sumpr.remove(pathid);
        print_file_summary(
            path,
            modified_time,
            file_processing_result,
            filetype,
            stack_size,
            logmessagetype,
            &summary_opt,
            &summary_print_opt,
            color,
            color_choice,
        );
    }
    eprintln!();
}

/// Printing for CLI option `--summary`; print an entry for invalid files
/// (one line).
///
/// Helper function to function `processing_loop`.
fn print_files_processpathresult(
    map_pathid_result: &MapPathIdToProcessPathResultOrdered,
    color_choice: &ColorChoice,
    color_default: &Color,
    color_error: &Color,
) {
    if map_pathid_result.is_empty() {
        return;
    }
    // local helper
    fn print_(
        buffer: String,
        color_choice: &ColorChoice,
        color: &Color,
    ) {
        print_colored_stderr(
            *color,
            Some(*color_choice),
            buffer.as_bytes(),
        );
    }

    for result in map_pathid_result.values() {
        match result {
            ProcessPathResult::FileValid(path, _)
            | ProcessPathResult::FileValidAppleUnifiedLogs { diagnostics: path, .. } => {
                // defo!("FileValid");
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
            }
            ProcessPathResult::FileErrEmpty(path, filetype) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_("(empty file)".to_string(), color_choice, color_error);
                print_(format!(" {}", filetype), color_choice, color_default);
            }
            ProcessPathResult::FileErrTooSmall(path, filetype, len) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_("(too small)".to_string(), color_choice, color_error);
                print_(format!(" ({} bytes) {}", len, filetype), color_choice, color_default);
            }
            ProcessPathResult::FileErrNoPermissions(path) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_("(no permissions)".to_string(), color_choice, color_error);
            }
            ProcessPathResult::FileErrNotSupported(path, message) => {
                // defo!("FileErrNotSupported 1");
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                // defo!("FileErrNotSupported 2");
                match message {
                    Some(m) => {
                        print_(format!("({})", m), color_choice, color_error);
                    }
                    None => {
                        print_("(not supported)".to_string(), color_choice, color_error);
                    }
                }
            }
            ProcessPathResult::FileErrNotAFile(path) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_("(not a file)".to_string(), color_choice, color_error);
            }
            ProcessPathResult::FileErrNotExist(path) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_("(does not exist)".to_string(), color_choice, color_error);
            }
            ProcessPathResult::FileErrLoadingLibrary(path, libname, filetype) => {
                print_(format!("File: {} {:?} ", fpath_to_prependpath(path), filetype), color_choice, color_default);
                print_(format!("(failed to load shared library {:?})", libname), color_choice, color_error);
            }
            ProcessPathResult::FileErr(path, message) => {
                print_(format!("File: {} ", fpath_to_prependpath(path)), color_choice, color_default);
                print_(format!("({})", message), color_choice, color_error);
            }
        }
        eprintln!();
    }
    eprintln!();
}
