// Generated from the card store by `just card header`: notes go below the end marker.
//! The Chain Veil {4}
//! Legendary Artifact
//!
//! At the beginning of your end step, if you didn't activate a loyalty ability of a planeswalker
//! this turn, you lose 2 life.
//! {4}, {T}: For each planeswalker you control, you may activate one of its loyalty abilities once
//! this turn as though none of its loyalty abilities have been activated this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONCE_MORE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLoyaltyActivations(1),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheChainVeil
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::PlaneswalkerLoyaltyActivations,
                    Span::ThisTurn,
                ),
                Comparison::AtMost,
                Amount::Fixed(0),
            ))
            .effect(&lose_life(you(), 2)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&change_rule(&ONCE_MORE, Duration::EndOfTurn)),
    ])
    .card();
