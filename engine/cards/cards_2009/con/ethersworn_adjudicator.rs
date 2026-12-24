// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethersworn Adjudicator {4}{U}
//! Artifact Creature — Vedalken Knight, 4/4
//!
//! Flying
//! {1}{W}{B}, {T}: Destroy target creature or enchantment.
//! {2}{U}: Untap this creature.
// End of the generated card header.
// Provisional (unread bf98b6b84018, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherswornAdjudicator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(this())),
    ])
    .card();
