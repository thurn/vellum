// Generated from the card store by `just card header`: notes go below the end marker.
//! Conspiracy Theorist {1}{R}
//! Creature — Human Shaman, 2/2
//!
//! Whenever this creature attacks, you may pay {1} and discard a card. If you do, draw a card.
//! Whenever you discard one or more nonland cards, you may exile one of them from your graveyard.
//! If you do, you may cast it this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ConspiracyTheorist
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Discards, Subject::A(nonland()))
                .whose(Players::You)
                .batched(),
        )
        .effect(&sequence(&[
            // A discarded card that went elsewhere, as one with madness does, is not in the
            // graveyard to exile.
            may_choose(
                you(),
                matching(&Objects::TriggeredOn, Filter::InZone(Zone::Graveyard)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_then(
                Condition::Did,
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.worded_this_turn(),
                ),
            ),
        ])),
    ])
    .card();
