// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifespark Spellbomb {1}
//! Artifact
//!
//! {G}, Sacrifice this artifact: Until end of turn, target land becomes a 3/3 creature that's still
//! a land.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 4221eef49c19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifesparkSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
