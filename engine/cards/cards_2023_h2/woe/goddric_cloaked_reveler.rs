// Generated from the card store by `just card header`: notes go below the end marker.
//! Goddric, Cloaked Reveler {1}{R}{R}
//! Legendary Creature — Human Noble, 3/3
//!
//! Haste
//! Celebration — As long as two or more nonland permanents entered the battlefield under your
//! control this turn, Goddric is a Dragon with base power and toughness 4/4, flying, and "{R}:
//! Dragons you control get +1/+0 until end of turn." (He loses all other creature types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoddricCloakedReveler
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[
            Modification::SetSubtype(Subtype::Dragon),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ],
    })])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
