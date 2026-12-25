// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigilant Martyr {W}
//! Creature — Human Cleric, 1/1
//!
//! Sacrifice this creature: Regenerate target creature.
//! {W}{W}, {T}, Sacrifice this creature: Counter target spell that targets an enchantment.
// End of the generated card header.
// Provisional (unread 819b6f7b253e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigilantMartyr
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
        Ability::activated(Cost::of(
            mana("{W}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::ENCHANTMENT),
                }),
                only: false,
            },
        ))
        .effect(&counter(target())),
    ])
    .card();
