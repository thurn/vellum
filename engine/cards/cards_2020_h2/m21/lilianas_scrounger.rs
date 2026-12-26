// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Scrounger {2}{B}
//! Creature — Human Wizard, 3/2
//!
//! At the beginning of each end step, if a creature died this turn, you may put a loyalty counter
//! on a Liliana planeswalker you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasScrounger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Subtype(Subtype::Liliana),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::Loyalty, 1),
            ])),
    ])
    .card();
