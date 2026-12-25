// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossoming Bogbeast {4}{G}
//! Creature — Beast, 3/3
//!
//! Whenever this creature attacks, you gain 2 life. Then creatures you control gain trample and get
//! +X/+X until end of turn, where X is the amount of life you gained this turn.
// End of the generated card header.
// Provisional (unread 2b3b564328e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlossomingBogbeast
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .joined(&[vellum_card::Join::StopThen])
        .effect(&sequence(&[
            gain_life(you(), 2),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                        &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
