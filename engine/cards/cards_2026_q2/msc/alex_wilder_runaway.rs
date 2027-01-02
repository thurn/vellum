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

/// An uncast creature was never cast. A cast from another player's hand or from outside the game
/// is one from anywhere other than your hand too.
const CAST_OUTSIDE_HAND: Condition = Condition::All(&[
    Condition::Cast(Objects::TriggeredOn),
    Condition::Not(&Condition::CastFrom(Objects::TriggeredOn, Zone::Hand)),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a creature cast from another player's hand with Sen Triplets gets +2/+0 and haste",
    )
    .interaction(&[Card::SenTriplets])
    .at(2, P1, TurnStep::End)
    .battlefield(
        P0,
        &[
            Card::SenTriplets,
            Card::AlexWilderRunaway,
            Card::Island,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P1, &[Prop::Vanilla])
    .library(P0, &[Card::Island; 4])
    .library(P1, &[Card::Swamp; 4])
    .actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(Prop::Vanilla),
        Resolve,
        Resolve,
        ME.pt(Prop::Vanilla, 4, 1),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        ME.done_attacking(),
        advance_to(3, TurnStep::PostcombatMain),
        THEM.life(16),
    ])];
}
