// Generated from the card store by `just card header`: notes go below the end marker.
//! Covert Cutpurse {2}{B}
//! Creature — Human Rogue, 2/1
//!
//! When this creature enters, destroy target creature you don't control that was dealt damage this
//! turn.
//! Disturb {4}{B} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Covetous Geist
//! Creature — Spirit Rogue, 2/2
//!
//! Flying, deathtouch
//! If Covetous Geist would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CovertCutpurse,
    PrintedShape::CovertCutpurse,
    &[
        Printed::CovertCutpurse
            .abilities(&[Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                        Filter::DealtDamageThisTurn,
                    ]),
                ))
                .effect(&destroy(target()))])
            .casting(&[CastingOption::Disturb(mana("{4}{B}"))]),
        Printed::CovetousGeist
            .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
            .abilities(&[Ability::replacing(&Replacement::put_into(
                &Filter::Named("Covetous Geist"),
                Zone::Graveyard,
                Zone::Exile,
            ))])
            .casting(&[CastingOption::Disturb(mana("{4}{B}"))]),
    ],
);
