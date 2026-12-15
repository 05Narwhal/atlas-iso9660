// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Julian A. Loy.
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! What this crate can do, as data (Y5 A1). The README table is generated from it;
//! `tests/capabilities.rs` fails when the two drift apart.

use atlas_fs_core::capability::{Capabilities, Cell, Feature as F, Kind, Level as L};

const ISO9660_READ: &[Cell] = &[
    Cell::new(F::Browse, L::GeneratedImages)
        .proof("doc:tools/y5/diff-check.sh")
        .note("Joliet and Rock Ridge picked automatically; genisoimage images, both forms"),
    Cell::new(F::ReadData, L::GeneratedImages).proof("doc:tools/y5/diff-check.sh"),
    Cell::new(F::SymLinks, L::GeneratedImages)
        .proof("doc:tools/y5/diff-check.sh")
        .note("Rock Ridge"),
    Cell::new(F::Metadata, L::GeneratedImages)
        .proof("doc:tools/y5/diff-check.sh")
        .note("Rock Ridge modes, owners and times"),
    Cell::new(F::Journal, L::NotApplicable),
    Cell::new(F::Compression, L::NotApplicable),
];

const ISO9660_WRITE: &[Cell] = &[Cell::new(F::Create, L::NotSupported)
    .note("an ISO image is authored whole (see atlas-optical); there is no in-place writer")];

/// What this crate reads and writes, per feature, and how each is known.
pub const CAPABILITIES: &[Capabilities] = &[Capabilities::new(
    "iso9660",
    "ISO 9660",
    Kind::Filesystem,
    ISO9660_READ,
    ISO9660_WRITE,
)
.crate_name("atlas-iso9660")];
