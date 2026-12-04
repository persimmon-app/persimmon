// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! One notification (spec D9, UI-37): where the work came from, what
//! happened, and which buttons it has.

use std::path::PathBuf;

/// Which buttons a notification has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// A batch's summary: Show files and Undo.
    Batch,
    /// One file: Show file.
    File,
    /// A failure: Show in History.
    Failed,
    /// A file waiting for the person: Open Persimmon.
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Where the work came from: a watch folder, "Finder", "Wheel" or
    /// "Drop window".
    pub subtitle: String,
    pub body: String,
    pub kind: NoticeKind,
    /// What Show files or Show file reveals.
    pub reveal: Option<PathBuf>,
}
