// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin, Tolarian Archmage {1}{U}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! When Barrin enters, return up to one other target creature or planeswalker to its owner's hand.
//! At the beginning of your end step, if a permanent was put into your hand from the battlefield
//! this turn, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrinTolarianArchmage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_hand(&Filter::Any)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
