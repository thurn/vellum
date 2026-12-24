// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue's Passage
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 7105336069a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoguesPassage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
