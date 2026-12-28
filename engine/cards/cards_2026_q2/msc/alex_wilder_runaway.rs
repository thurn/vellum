// Generated from the card store by `just card header`: notes go below the end marker.
//! Alex Wilder, Runaway {1}{R}
//! Legendary Creature — Human Hero Villain, 1/3
//!
//! Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere other
//! than your hand, it gets +2/+0 and gains haste until end of turn.
//! Escape—{2}{R}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const YOUR_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::ThisOr(YOUR_CREATURE));

const CAST_OUTSIDE_HAND: Condition = Condition::Any(&[
    Condition::CastFrom(Objects::TriggeredOn, Zone::Graveyard),
    Condition::CastFrom(Objects::TriggeredOn, Zone::Exile),
    Condition::CastFrom(Objects::TriggeredOn, Zone::Library),
    Condition::CastFrom(Objects::TriggeredOn, Zone::Command),
]);

pub static CARD: CardDef = Printed::AlexWilderRunaway
    .abilities(&[
        Ability::triggered(&ENTERS)
            .only_if(&CAST_OUTSIDE_HAND)
            .effect(&modify(
                Objects::TriggeredOn,
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{R}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
