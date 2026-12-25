// Generated from the card store by `just card header`: notes go below the end marker.
//! Tin Street Gossip {2}{R}{G}
//! Creature — Lizard Advisor, 4/4
//!
//! Vigilance
//! {T}: Add {R}{G}. Spend this mana only to cast face-down spells or to turn creatures face up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_FACE_DOWN: ManaRestriction = ManaRestriction {
    cast: Filter::FaceDown,
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::TURN_CREATURE_FACE_UP),
    rider: None,
};

pub static CARD: CardDef = Printed::TinStreetGossip
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::one(ManaColor::Red), Term::one(ManaColor::Green)],
    )
    .spent_only(&FOR_FACE_DOWN)])
    .card();
