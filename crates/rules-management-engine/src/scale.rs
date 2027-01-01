//! The risk scale, and the tiers that have to be in it.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::categories::Category;
use crate::document::Document;
use crate::layer::{Fault, Layer};
use crate::project::{FILE, Project};

/// One risk tier.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Tier {
    /// Its name.
    pub id: String,
    /// What a fault does to a project of this tier.
    pub meaning: String,
}

/// The risk tiers of an organization, from lowest to highest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RiskScale {
    /// The tiers.
    pub tiers: Vec<Tier>,
}

impl RiskScale {
    /// The document that this scale makes.
    ///
    /// # Errors
    ///
    /// Returns the fault if two tiers have one name.
    pub fn into_document(self) -> Result<Document, Vec<String>> {
        let mut seen = BTreeSet::new();
        let twice = self.tiers.iter().find(|tier| !seen.insert(&tier.id));
        if let Some(tier) = twice {
            return Err(vec![format!("entity.tiers: '{}' is there twice", tier.id)]);
        }
        Ok(Document::Scale(self))
    }
}

/// The risk scale of the first layer that has one.
pub fn of<'a>(shared: &'a [Layer], project: &'a Project) -> Option<&'a RiskScale> {
    let mut layers = shared.iter().chain([&project.layer]);
    layers.find_map(|layer| layer.scales.first().map(|(_, scale)| scale))
}

/// The faults that show only when all layers are seen together: scales that
/// differ, and tiers that no scale has.
pub fn faults(shared: &[Layer], project: &Project) -> Vec<Fault> {
    let layers = || shared.iter().chain([&project.layer]);
    let mut scales = layers().flat_map(|layer| layer.scales.iter().map(move |one| (layer, one)));
    let first = scales.next();
    if let Some((first_layer, (first_file, first_scale))) = first {
        let others = scales.filter(|(_, (_, scale))| scale != first_scale);
        let differ: Vec<Fault> = others
            .map(|(layer, (file, _))| Fault {
                layer: layer.name.clone(),
                file: file.clone(),
                message: format!(
                    "its risk scale differs from the one of {}, '{first_file}'. There can be \
                     only one",
                    first_layer.name
                ),
            })
            .collect();
        if !differ.is_empty() {
            return differ;
        }
    }
    let scale = first.map(|(_, (_, scale))| scale);
    let of_layers = layers().flat_map(|layer| {
        let used = layer.tiers.iter();
        used.flat_map(move |(file, tiers)| unknown(&layer.name, file, tiers, scale))
    });
    let own = project.file.categories.get(&Category::RiskTier);
    let of_file = own.map(|tiers| unknown(&project.layer.name, FILE, tiers, scale));
    of_layers.chain(of_file.into_iter().flatten()).collect()
}

fn unknown(
    layer: &str,
    file: &str,
    used: &BTreeSet<String>,
    scale: Option<&RiskScale>,
) -> Vec<Fault> {
    let known: Vec<&str> = scale.map_or_else(Vec::new, |scale| {
        scale.tiers.iter().map(|tier| tier.id.as_str()).collect()
    });
    let hint = if known.is_empty() {
        "no layer has a risk scale".to_owned()
    } else {
        format!("the risk scale has {}", known.join(", "))
    };
    let missing = used.iter().filter(|tier| !known.contains(&tier.as_str()));
    missing
        .map(|tier| Fault {
            layer: layer.to_owned(),
            file: file.to_owned(),
            message: format!("the risk tier '{tier}' is not known: {hint}"),
        })
        .collect()
}
