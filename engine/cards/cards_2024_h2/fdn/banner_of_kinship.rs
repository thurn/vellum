// Generated from the card store by `just card header`: notes go below the end marker.
//! Banner of Kinship {5}
//! Artifact
//!
//! As this artifact enters, choose a creature type. This artifact enters with a fellowship counter
//! on it for each creature you control of the chosen type.
//! Creatures you control of the chosen type get +1/+1 for each fellowship counter on this artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature you control of the chosen type."
const KIN: Filter = Filter::All(&[
    creature(),
    yours(),
    Filter::Chosen(ChosenKind::CreatureType),
]);
const FELLOWSHIP: Amount = Amount::Counters(Objects::This, CounterKind::Fellowship);

pub static CARD: CardDef = Printed::BannerOfKinship
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Fellowship,
            &Amount::Count(&permanents(KIN)),
        ))
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(KIN),
            condition: None,
            modifications: &[Modification::pt_by(&FELLOWSHIP, &FELLOWSHIP, PtSigns::Plus)],
        }),
    ])
    .card();
