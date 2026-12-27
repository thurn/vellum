// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira of the Ghitu {1}{U}{R}
//! Legendary Creature — Human Wizard, 2/2
//!
//! {2}, Exile a nonland card from your hand: Put four time counters on the exiled card. If it
//! doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time counter.
//! When the last is removed, you may cast it without paying its mana cost. If it's a creature, it
//! has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_FROM_HAND: CostPart =
    CostPart::exile(1, Zone::Hand, Filter::Not(&Filter::Types(Types::LAND)));

pub static CARD: CardDef = Printed::JhoiraOfTheGhitu
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[NONLAND_FROM_HAND])).effect(&sequence(&[
            add_counters(Objects::Paid(CostAction::Exile), CounterKind::Time, 4),
            Effect::Keyword(&KeywordEffect::GainSuspend(Objects::Paid(
                CostAction::Exile,
            ))),
        ])),
    ])
    .card();
