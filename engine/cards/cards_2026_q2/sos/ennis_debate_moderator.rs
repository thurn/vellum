// Generated from the card store by `just card header`: notes go below the end marker.
//! Ennis, Debate Moderator {1}{W}
//! Legendary Creature — Human Cleric, 1/1
//!
//! When Ennis enters, exile up to one other target creature you control. Return that card to the
//! battlefield under its owner's control at the beginning of the next end step.
//! At the beginning of your end step, if one or more cards were put into exile this turn, put a
//! +1/+1 counter on Ennis.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnnisDebateModerator
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::CardsPutIntoExile,
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
