// Generated from the card store by `just card header`: notes go below the end marker.
//! Purging Stormbrood {4}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Ward—Pay 2 life.
//! When this creature enters, remove all counters from up to one target creature.
//!
//! Absorb Essence {1}{W}
//! Instant — Omen
//!
//! Target creature gets +2/+2 and gains lifelink and hexproof until end of turn. (Then shuffle this
//! card into its owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PurgingStormbrood,
    PrintedShape::PurgingStormbrood,
    &[
        Printed::PurgingStormbrood
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
                when_enters(&Effect::Counters(
                    CounterEffect::RemoveAllCounters(target()),
                ))
                .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature())),
            ]),
        Printed::AbsorbEssence.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::LIFELINK.union(Keywords::HEXPROOF)),
                ],
                Duration::EndOfTurn,
            ))]),
    ],
);
