//! Every service crate the umbrella depends on has a `service-<name>`
//! feature, is part of `full`, and is re-exported as `winterbaume::<name>`.

use std::collections::BTreeSet;

const MANIFEST: &str = include_str!("../Cargo.toml");
const LIB: &str = include_str!("../src/lib.rs");

/// The lines of the manifest's `[section]` table.
fn section(name: &str) -> Vec<&'static str> {
    let header = format!("[{name}]");
    MANIFEST
        .lines()
        .skip_while(|line| line.trim() != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .collect()
}

#[test]
fn every_service_dependency_has_a_feature_in_full_and_a_re_export() {
    let services: BTreeSet<String> = section("dependencies")
        .iter()
        .filter(|line| line.contains("optional = true"))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|dep| dep.strip_prefix("winterbaume-"))
        .map(str::to_string)
        .collect();
    assert!(!services.is_empty());

    let features = section("features");
    let declared: BTreeSet<String> = features
        .iter()
        .filter_map(|line| line.strip_prefix("service-"))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_string)
        .collect();
    let full: BTreeSet<String> = features
        .iter()
        .skip_while(|line| !line.starts_with("full = ["))
        .take_while(|line| !line.starts_with(']'))
        .filter_map(|line| line.trim().strip_prefix("\"service-"))
        .filter_map(|rest| rest.strip_suffix("\","))
        .map(str::to_string)
        .collect();

    for service in &services {
        let module = service.replace('-', "_");
        assert!(declared.contains(service), "no `service-{service}` feature");
        assert!(
            features
                .contains(&format!("service-{service} = [\"dep:winterbaume-{service}\"]").as_str()),
            "`service-{service}` does not enable `winterbaume-{service}`"
        );
        assert!(full.contains(service), "`full` lacks `service-{service}`");
        assert!(
            LIB.contains(&format!(
                "#[cfg(feature = \"service-{service}\")]\npub use winterbaume_{module} as {module};"
            )),
            "`winterbaume-{service}` is not re-exported as `winterbaume::{module}`"
        );
    }
    assert_eq!(declared, services, "features without a service dependency");
}
