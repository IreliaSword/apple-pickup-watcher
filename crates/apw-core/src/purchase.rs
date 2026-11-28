//! Phase-one purchase assistance. No cart, account or payment requests.
use crate::catalog::Catalog;
use crate::model::{Availability, Category, Product, Target};
use crate::watcher::TargetState;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CheckoutMode {
    #[default]
    Account,
    Guest,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PurchasePreferences {
    pub enabled: bool,
    pub checkout_mode: CheckoutMode,
    /// Locale + SKU, not a store: reordering never changes eligible stores.
    pub priority: Vec<String>,
}

pub fn product_key(target: &Target) -> String {
    format!("{}|{}", target.locale, target.part_number)
}

impl PurchasePreferences {
    pub fn normalize(&mut self, targets: &[Target]) {
        let allowed: HashSet<_> = targets.iter().map(product_key).collect();
        let mut seen = HashSet::new();
        self.priority
            .retain(|key| allowed.contains(key) && seen.insert(key.clone()));
        for target in targets {
            let key = product_key(target);
            if seen.insert(key.clone()) {
                self.priority.push(key);
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseProduct {
    pub key: String,
    pub title: String,
    pub part_number: String,
    pub store_titles: Vec<String>,
}

fn supported(product: &Product) -> bool {
    product.category == Category::Iphone
        && product.family == "iphoneduo"
        && matches!(product.capacity.as_str(), "512GB" | "1TB")
        // Catalog resolves dimension tokens into Japanese display values.
        && matches!(product.color.as_str(), "ナイトスカイ" | "スターホワイト" | "nightsky" | "starwhite")
}

pub fn products(
    targets: &[Target],
    catalog: &Catalog,
    preferences: &PurchasePreferences,
) -> Vec<PurchaseProduct> {
    let japanese: HashMap<_, _> = catalog
        .products("ja_JP")
        .unwrap_or_default()
        .into_iter()
        .filter(supported)
        .map(|p| (p.part_number.clone(), p))
        .collect();
    let mut out: Vec<PurchaseProduct> = Vec::new();
    for target in targets.iter().filter(|t| t.locale == "ja_JP") {
        let Some(product) = japanese.get(&target.part_number) else {
            continue;
        };
        let key = product_key(target);
        if let Some(entry) = out.iter_mut().find(|e| e.key == key) {
            if !entry.store_titles.contains(&target.store_title) {
                entry.store_titles.push(target.store_title.clone());
            }
        } else {
            out.push(PurchaseProduct {
                key,
                title: product.title.clone(),
                part_number: product.part_number.clone(),
                store_titles: vec![target.store_title.clone()],
            });
        }
    }
    out.sort_by_key(|p| {
        preferences
            .priority
            .iter()
            .position(|k| k == &p.key)
            .unwrap_or(usize::MAX)
    });
    out
}

/// Reconcile actual new-arrival events against the latest snapshot and settings.
pub fn choose(
    pending: &HashMap<String, Option<u64>>,
    snapshot: &[TargetState],
    targets: &[Target],
    catalog: &Catalog,
    preferences: &PurchasePreferences,
) -> Option<Target> {
    // A fresh arrival anchors this batch, but continuously available higher-
    // ranked variants checked in the same batch are equally valid candidates.
    let checked_at = pending.values().copied().flatten().max()?;
    products(targets, catalog, preferences)
        .iter()
        .find_map(|product| {
            targets
                .iter()
                .filter(|t| product_key(t) == product.key)
                .find_map(|target| {
                    snapshot
                        .iter()
                        .find(|s| {
                            s.target.key() == target.key()
                                && s.last_checked_ms == Some(checked_at)
                                && s.availability == Availability::InStock
                        })
                        .map(|_| target.clone())
                })
        })
}

/// Official SKU entry, not an assertion that the browser selected or added it.
pub fn product_url(target: &Target, catalog: &Catalog) -> Result<String, String> {
    let product = catalog
        .product_by_part(&target.locale, &target.part_number)
        .ok_or("本地目录找不到该 SKU，未打开页面；请先核对型号目录。")?;
    if target.locale != "ja_JP" || !supported(&product) {
        return Err("首阶段只支持日本站 iPhone Duo 512GB / 1TB 的已监控目标。".into());
    }
    let Some((number, suffix)) = product.part_number.split_once('/') else {
        return Err("SKU 格式不兼容，未打开页面。".into());
    };
    if number.is_empty()
        || suffix.is_empty()
        || !number.bytes().all(|c| c.is_ascii_alphanumeric())
        || !suffix.bytes().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("SKU 格式不兼容，未打开页面。".into());
    }
    Ok(format!(
        "https://www.apple.com/jp/shop/product/{number}/{suffix}"
    ))
}

#[cfg(test)]
#[path = "purchase_tests.rs"]
mod tests;
