//! A reconstructed Apple Unified Log record rendered as JSONL.

use crate::common::JsonBytes;
use crate::data::common::{
    DtBegEndPair,
    DtBegEndPairOpt,
    PrintableEvent,
};
use crate::data::datetime::DateTimeL;

pub struct Aul {
    dt: DateTimeL,
    dt_beg_end: DtBegEndPairOpt,
    json: JsonBytes,
}

impl Aul {
    pub fn new(dt: DateTimeL, dt_beg_end: DtBegEndPair, mut json: JsonBytes) -> Self {
        json.push(b'\n');

        Self {
            dt,
            dt_beg_end: Some(dt_beg_end),
            json,
        }
    }
}

impl PrintableEvent for Aul {
    fn dt(&self) -> &DateTimeL {
        &self.dt
    }

    fn dt_beg_end(&self) -> &DtBegEndPairOpt {
        &self.dt_beg_end
    }

    fn as_bytes(&self) -> &[u8] {
        &self.json
    }
}

impl std::fmt::Debug for Aul {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Aul")
            .field("dt", &self.dt)
            .field("dt_beg_end", &self.dt_beg_end)
            .field("json bytes", &self.json.len())
            .finish()
    }
}
