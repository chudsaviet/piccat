use chrono::NaiveDate;

pub const RAW_FILES: [&'static str; 6] = ["orf", "ori", "cr3", "dng", "arw", "nef"];

pub const DEFAULT_DATE: NaiveDate = NaiveDate::from_ymd_opt(0, 1, 1).unwrap();

pub const DOP_EXTENSION: &'static str = "dop";