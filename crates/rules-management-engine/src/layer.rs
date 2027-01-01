//! A layer: the documents of one owner.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;

use crate::categories::Category;
use crate::checker::Checker;
use crate::document::{Document, Entry, RuleId, Waiver};
use crate::folder::Files;
use crate::scale::RiskScale;

/// Why one file was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fault {
    /// The layer.
    pub layer: String,
    /// The file.
    pub file: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, '{}': {}", self.layer, self.file, self.message)
    }
}

/// The active documents of one owner.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layer {
    /// Its name.
    pub name: String,
    /// The digest of the artifact it comes from, if it comes from one.
    pub digest: Option<String>,
    /// The active entries, one for each ID.
    pub entries: BTreeMap<RuleId, Entry>,
    /// The entries that are not active, each with its status.
    pub unused: Vec<(Entry, String)>,
    /// The waivers.
    pub waivers: Vec<Waiver>,
    /// The risk scales, each with its file.
    pub scales: Vec<(String, RiskScale)>,
    /// The risk tiers that each file names.
    pub tiers: Vec<(String, BTreeSet<String>)>,
    /// Each fault of its files. A layer with one is not used.
    pub faults: Vec<Fault>,
}

impl Layer {
    /// Reads and checks each file.
    pub(crate) fn read(name: &str, files: Files, checker: &mut Checker) -> Self {
        let mut layer = Self {
            name: name.to_owned(),
            ..Self::default()
        };
        for (file, message) in files.refused {
            layer.refuse(&file, message);
        }
        let mut first_files: BTreeMap<RuleId, String> = BTreeMap::new();
        for (file, content) in files.documents {
            match checker.read(&content) {
                Ok(document) => layer.add(&file, document, &mut first_files),
                Err(faults) => faults.into_iter().for_each(|one| layer.refuse(&file, one)),
            }
        }
        layer
    }

    fn refuse(&mut self, file: &str, message: String) {
        self.faults.push(Fault {
            layer: self.name.clone(),
            file: file.to_owned(),
            message,
        });
    }

    fn add(&mut self, file: &str, document: Document, first: &mut BTreeMap<RuleId, String>) {
        let entry = match document {
            Document::Entry(entry) => entry,
            Document::Waiver(waiver) => return self.waivers.push(waiver),
            Document::Scale(scale) => return self.scales.push((file.to_owned(), scale)),
            Document::Unused(entry, status) => return self.unused.push((entry, status)),
        };
        if let Some(other) = first.get(&entry.id) {
            let message = format!("'{other}' has an active entry '{}' too", entry.id);
            return self.refuse(file, message);
        }
        if let Some(tiers) = entry.applies_to.get(&Category::RiskTier) {
            self.tiers.push((file.to_owned(), tiers.clone()));
        }
        first.insert(entry.id.clone(), file.to_owned());
        self.entries.insert(entry.id.clone(), entry);
    }
}
