// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverberating Summons {1}{R}
//! Enchantment
//!
//! At the beginning of each combat, if you've cast two or more spells this turn, this enchantment
//! becomes a 3/3 Monk creature with haste in addition to its other types until end of turn.
//! {1}{R}, Discard your hand, Sacrifice this enchantment: Draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_SPELLS: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::ReverberatingSummons
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .only_if(&TWO_SPELLS)
        .effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Monk),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::DiscardHand, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
