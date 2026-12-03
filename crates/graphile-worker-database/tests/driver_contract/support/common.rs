use super::super::*;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn database_url() -> String {
    std::env::var("DATABASE_URL").expect("DATABASE_URL must be set")
}

pub(crate) fn timestamp() -> OffsetDateTime {
    datetime!(2026-05-09 10:11:12.123456 -04:00)
}

pub(crate) fn unique_channel(prefix: &str) -> String {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    // Reconnect tests can start on the same clock tick. Give each fixture
    // its own notification channels and application name even in that case.
    let process = std::process::id();
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{process:x}_{id:x}")
}
