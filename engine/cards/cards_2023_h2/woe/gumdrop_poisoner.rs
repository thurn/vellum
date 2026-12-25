// Generated from the card store by `just card header`: notes go below the end marker.
//! Gumdrop Poisoner {2}{B}
//! Creature — Human Warlock, 3/2
//!
//! Lifelink
//! When this creature enters, up to one target creature gets -X/-X until end of turn, where X is
//! the amount of life you gained this turn.
//!
//! Tempt with Treats {B}
//! Instant — Adventure
//!
//! Create a Food token. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 632acdc05e78, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = card_with_shape(
    Card::GumdropPoisoner,
    PrintedShape::GumdropPoisoner,
    &[
        Printed::GumdropPoisoner
            .keywords(Keywords::LIFELINK)
            .abilities(&[Ability::triggered(&Trigger::ENTERS)
                .where_x()
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&modify(
                    target(),
                    &[Modification::minus_pt_by(
                        &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                        &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    )],
                    Duration::EndOfTurn,
                ))]),
        Printed::TemptWithTreats.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &FOOD,
            1,
        ))]),
    ],
)
.creating(&[&FOOD]);
