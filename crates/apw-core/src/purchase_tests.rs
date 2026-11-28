use super::*;
use crate::config::Settings;

fn target(part: &str, store: &str) -> Target {
    Target {
        locale: "ja_JP".into(),
        part_number: part.into(),
        store_number: store.into(),
        store_title: store.into(),
        product_name: "untrusted display name".into(),
        companion_part: None,
        pickup_location: None,
    }
}
fn state(target: &Target, availability: Availability, at: u64) -> TargetState {
    TargetState {
        target: target.clone(),
        availability,
        last_checked_ms: Some(at),
        consecutive_failures: 0,
    }
}

#[test]
fn old_settings_are_opt_in_and_both_modes_roundtrip() {
    let settings: Settings = serde_json::from_str("{}").unwrap();
    assert!(!settings.purchase_assistant.enabled);
    assert_eq!(
        settings.purchase_assistant.checkout_mode,
        CheckoutMode::Account
    );
    let preferences = PurchasePreferences {
        checkout_mode: CheckoutMode::Guest,
        ..Default::default()
    };
    assert_eq!(
        serde_json::from_str::<PurchasePreferences>(&serde_json::to_string(&preferences).unwrap())
            .unwrap(),
        preferences
    );
    assert!(serde_json::from_str::<PurchasePreferences>(r#"{"checkoutMode":"unknown"}"#).is_err());
}

#[test]
fn normalization_retains_order_deduplicates_and_appends_new_products() {
    let a = target("MK264J/A", "R1");
    let b = target("MK274J/A", "R2");
    let mut prefs = PurchasePreferences {
        priority: vec![product_key(&b), product_key(&b), "injected".into()],
        ..Default::default()
    };
    prefs.normalize(&[a.clone(), b.clone(), target("MK264J/A", "R3")]);
    assert_eq!(prefs.priority, [product_key(&b), product_key(&a)]);
    prefs.normalize(std::slice::from_ref(&a));
    assert_eq!(prefs.priority, [product_key(&a)]);
}

#[test]
fn selection_uses_priority_not_event_order_and_never_changes_store() {
    let a = target("MK264J/A", "R1");
    let b = target("MK274J/A", "R2");
    let targets = vec![a.clone(), b.clone()];
    let prefs = PurchasePreferences {
        priority: vec![product_key(&b), product_key(&a)],
        ..Default::default()
    };
    let pending = HashMap::from([(a.key().0, Some(10)), (b.key().0, Some(10))]);
    let snapshot = vec![
        state(&a, Availability::InStock, 10),
        state(&b, Availability::InStock, 10),
    ];
    let catalog = Catalog::new();
    assert_eq!(
        choose(&pending, &snapshot, &targets, &catalog, &prefs).unwrap(),
        b
    );
    assert_eq!(
        products(&[a.clone(), target("MK264J/A", "R3")], &catalog, &prefs).len(),
        1
    );
    assert!(
        choose(
            &pending,
            &snapshot,
            &[target("MK274J/A", "OTHER")],
            &catalog,
            &prefs
        )
        .is_none()
    );
    assert!(
        choose(
            &pending,
            &[state(&a, Availability::InStock, 9)],
            &targets,
            &catalog,
            &prefs
        )
        .is_none()
    );
    assert!(
        choose(
            &pending,
            &[state(&a, Availability::OutOfStock, 10)],
            &targets,
            &catalog,
            &prefs
        )
        .is_none()
    );
    assert!(choose(&HashMap::new(), &snapshot, &targets, &catalog, &prefs).is_none());
}

#[test]
fn fresh_continuous_stock_keeps_priority_without_a_repeated_arrival_event() {
    let low = target("MK264J/A", "R1");
    let high = target("MK274J/A", "R2");
    let targets = vec![low.clone(), high.clone()];
    let prefs = PurchasePreferences {
        priority: vec![product_key(&high), product_key(&low)],
        ..Default::default()
    };
    let catalog = Catalog::new();
    // Only low changed to InStock. Both variants were actually checked this round.
    let pending = HashMap::from([(low.key().0, Some(10))]);
    let fresh = vec![
        state(&low, Availability::InStock, 10),
        state(&high, Availability::InStock, 10),
    ];
    assert_eq!(
        choose(&pending, &fresh, &targets, &catalog, &prefs).unwrap(),
        high
    );
    // Old high-priority stock cannot override a fresh lower-priority arrival.
    let stale = vec![
        state(&low, Availability::InStock, 10),
        state(&high, Availability::InStock, 9),
    ];
    assert_eq!(
        choose(&pending, &stale, &targets, &catalog, &prefs).unwrap(),
        low
    );
    // A delayed old arrival cannot start a task from a later snapshot.
    let delayed = HashMap::from([(low.key().0, Some(9))]);
    assert!(choose(&delayed, &fresh, &targets, &catalog, &prefs).is_none());
    let unchecked = HashMap::from([(low.key().0, None)]);
    assert!(choose(&unchecked, &fresh, &targets, &catalog, &prefs).is_none());
}

#[test]
fn sku_entry_is_allowlisted_and_unsupported_targets_do_not_fall_back() {
    let catalog = Catalog::new();
    assert_eq!(
        product_url(&target("MK264J/A", "R1"), &catalog).unwrap(),
        "https://www.apple.com/jp/shop/product/MK264J/A"
    );
    for part in [
        "MK244J/A",
        "https://evil.example/",
        "unknown",
        "../../anything",
    ] {
        assert!(product_url(&target(part, "R1"), &catalog).is_err());
    }
    for part in ["MK264J/A", "MK274J/A", "MK284J/A", "MK294J/A"] {
        assert!(
            supported(&catalog.product_by_part("ja_JP", part).unwrap()),
            "{part}"
        );
    }
    let mut unsupported_color = catalog.product_by_part("ja_JP", "MK264J/A").unwrap();
    unsupported_color.color = "new-unrequested-color".into();
    assert!(!supported(&unsupported_color));
    let mut foreign = target("MK264J/A", "R1");
    foreign.locale = "zh_CN".into();
    assert!(product_url(&foreign, &catalog).is_err());
}
