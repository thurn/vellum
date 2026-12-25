// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Vryn {3}{U}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, draw three cards, then discard a card.
//!
//! Overloaded Mage-Ring
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Copy target spell you control. You may choose new targets for
//! the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfVryn,
    PrintedShape::InvasionOfVryn,
    &[
        Printed::InvasionOfVryn
            .abilities(&[
                Ability::siege(),
                when_enters(&sequence(&[draw(you(), 3), discard(you(), 1)])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::Then])]),
        Printed::OverloadedMageRing
            .abilities(&[Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::TAP, CostPart::SACRIFICE],
            ))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell(target()))])
            .wordings(&[Wording::of(0).joined(&[Join::Stop])]),
    ],
);
