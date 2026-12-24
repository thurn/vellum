// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Automaton {2}
//! Artifact Creature — Construct, 0/4
//!
//! Defender
//! {T}: Add {C}{C}. Spend this mana only to activate abilities.
//! {2}, {T}: When you next activate an exhaust ability that isn't a mana ability this turn, copy
//! it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to activate abilities": of any source, and it casts nothing.
static ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Any),
    rider: None,
};

pub static CARD: CardDef = Printed::PitAutomaton
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ABILITIES),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&delay(2)),
        Ability::triggered(&Trigger::activates_exhaust_not_for_mana(Players::You).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
