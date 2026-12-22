// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocence Kami {3}{W}{W}
//! Creature — Spirit, 2/3
//!
//! {W}, {T}: Tap target creature.
//! Whenever you cast a Spirit or Arcane spell, untap this creature.
// End of the generated card header.
// Phase draft 0faa7a011edd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnocenceKami
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&Effect::Untap(this())),
    ])
    .card();
