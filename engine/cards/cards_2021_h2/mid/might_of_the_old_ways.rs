// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Old Ways {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Coven — Then if you control three or more creatures with different powers, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfTheOldWays
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Distinct(
                        Quality::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .flavor_words(&[FlavorWord::last(0, "Coven")])
    .card();
