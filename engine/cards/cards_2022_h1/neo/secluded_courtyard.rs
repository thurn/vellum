// Generated from the card store by `just card header`: notes go below the end marker.
//! Secluded Courtyard
//! Land
//!
//! As this land enters, choose a creature type.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen type
//! or activate an ability of a creature source of the chosen type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OF_THE_TYPE: Filter = Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]);

static FOR_THE_TYPE: ManaRestriction = ManaRestriction {
    cast: OF_THE_TYPE,
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&OF_THE_TYPE),
    rider: None,
};

pub static CARD: CardDef = Printed::SecludedCourtyard
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&FOR_THE_TYPE),
    ])
    .card();
