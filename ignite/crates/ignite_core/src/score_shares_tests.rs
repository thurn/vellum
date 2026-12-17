//! The catch prior pooled over the parts of a check's name.
use super::*;

fn name(text: &str) -> CheckName {
    CheckName::new(text).unwrap()
}

/// An interface-shaped family of 40 subjects in 6 windows. Its 6 catches all fell in the two
/// narrow windows, each in a different subject, as train 7's 73 interface defects clustered in a
/// few phone and scaled windows while the large desktop windows caught almost nothing alone.
#[test]
fn checks_in_the_windows_that_catch_most_rank_above_the_rest_at_equal_cost() {
    let windows = [
        "375x647",
        "667x375@2",
        "1920x1080",
        "2560x1080",
        "1440x900",
        "5120x1440",
    ];
    let names: Vec<CheckName> = (0..40)
        .flat_map(|s| windows.map(|w| name(&format!("ui:story/s{s:02}/m/one/{w}"))))
        .collect();
    let caught = [
        "ui:story/s00/m/one/375x647",
        "ui:story/s01/m/one/667x375@2",
        "ui:story/s02/m/one/375x647",
        "ui:story/s03/m/one/667x375@2",
        "ui:story/s04/m/one/375x647",
        "ui:story/s05/m/one/667x375@2",
    ]
    .map(name);
    let counts: BTreeMap<&CheckName, u32> = caught.iter().map(|c| (c, 1)).collect();
    let refs: Vec<&CheckName> = names.iter().collect();
    let lifts = lifts(&refs, &counts);
    let lift = |text: &str| lifts[names.iter().position(|n| n.as_str() == text).unwrap()];
    // Pooling moves the family's prior between its checks and keeps its total.
    #[allow(clippy::cast_precision_loss)]
    let mean = lifts.iter().sum::<f64>() / lifts.len() as f64;
    assert!((mean - 1.0).abs() < 1e-9, "{mean}");
    // In a subject that caught nothing, the narrow windows outrank every large one.
    let narrow = lift("ui:story/s30/m/one/375x647");
    let wide = lift("ui:story/s30/m/one/1920x1080");
    assert!(narrow > 1.0 && wide < 1.0, "{narrow} {wide}");
    // A subject whose narrow window caught a defect lifts its other windows too, but a large
    // window there still ranks below a narrow window anywhere.
    assert!(lift("ui:story/s00/m/one/1920x1080") > wide);
    assert!(lift("ui:story/s00/m/one/1920x1080") < narrow);
    // At equal cost and failure rate, value follows the lift.
    let value = |text: &str| value(0, 0.05, lift(text), 1.0, 0.5);
    assert!(value("ui:story/s30/m/one/667x375@2") > value("ui:story/s30/m/one/5120x1440"));
}

#[test]
fn a_family_without_catches_or_parts_keeps_the_value_before_pooling() {
    let flat = [name("unit:a"), name("unit:b"), name("unit:c")];
    let refs: Vec<&CheckName> = flat.iter().collect();
    let counts = BTreeMap::from([(&flat[0], 3)]);
    assert_eq!(lifts(&refs, &counts), [1.0, 1.0, 1.0]);
    let parted = [name("ui:a/x"), name("ui:b/y")];
    let refs: Vec<&CheckName> = parted.iter().collect();
    assert_eq!(lifts(&refs, &BTreeMap::new()), [1.0, 1.0]);
}

#[test]
fn severity_multiplies_a_value() {
    assert!((value(1, 0.05, 1.0, 1.0, 2.0) - 1.0).abs() < 1e-12);
    assert!((value(1, 0.05, 1.0, 10.0, 2.0) - 10.0).abs() < 1e-12);
    assert!((value(0, 0.05, 2.0, 3.0, 1.0) - 6.0).abs() < 1e-12);
}
