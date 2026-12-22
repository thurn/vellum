// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Dragon {5}{U}{U}
//! Creature — Dragon, 5/6
//!
//! Flying
//! Whenever this creature attacks or blocks, scry 2.
//!
//! Psionic Pulse {2}{U}
//! Instant — Adventure
//!
//! Counter target noncreature spell. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Phase draft 4b1f8387d5bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = scry(you(), 2);

pub static CARD: CardDef = card_with_shape(
    Card::SapphireDragon,
    PrintedShape::SapphireDragon,
    &[
        Printed::SapphireDragon
            .keywords(Keywords::FLYING)
            .abilities(&[
                whenever_attacks(&PAIRED_EFFECT_0),
                Ability::triggered(&Trigger::BLOCKS)
                    .effect(&PAIRED_EFFECT_0)
                    .in_paragraph_before(),
            ]),
        Printed::PsionicPulse.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&counter(target()))]),
    ],
);
