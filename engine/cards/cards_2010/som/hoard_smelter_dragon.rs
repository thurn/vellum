// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoard-Smelter Dragon {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! {3}{R}: Destroy target artifact. This creature gets +X/+0 until end of turn, where X is that
//! artifact's mana value.
// End of the generated card header.
// Provisional (unread 2fdeb06a3216, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoardSmelterDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(target()),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Artifact))])])
    .card();
