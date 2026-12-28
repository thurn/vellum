//! Keyword actions ([CR 701](https://yawgatog.com/resources/magic-rules/#R701)).

use vellum_scenario::Scenario;

pub mod airbend;
pub mod assimilate;
pub mod becomes_aura;
pub mod blight;
pub mod bolster;
pub mod connive;
pub mod counter;
pub mod discover;
pub mod earthbend;
pub mod endure;
pub mod explore;
pub mod fateseal;
pub mod fight;
pub mod manifest;
pub mod manifest_dread;
pub mod monstrosity;
pub mod recruit;
pub mod sacrifice;
pub mod search;
pub mod shuffle;
pub mod tap;
pub mod transform;

/// The keyword action modules' scenarios by card, which [`super::by_card`] reads. Each module
/// lists its own in its `BY_CARD`.
pub(super) static MODULES: &[&[(&str, &[Scenario])]] = &[
    airbend::BY_CARD,
    assimilate::BY_CARD,
    blight::BY_CARD,
    becomes_aura::BY_CARD,
    bolster::BY_CARD,
    connive::BY_CARD,
    counter::BY_CARD,
    discover::BY_CARD,
    earthbend::BY_CARD,
    endure::BY_CARD,
    explore::BY_CARD,
    fateseal::BY_CARD,
    fight::BY_CARD,
    manifest::BY_CARD,
    manifest_dread::BY_CARD,
    monstrosity::BY_CARD,
    recruit::BY_CARD,
    sacrifice::BY_CARD,
    search::BY_CARD,
    shuffle::BY_CARD,
    tap::BY_CARD,
    transform::BY_CARD,
];
