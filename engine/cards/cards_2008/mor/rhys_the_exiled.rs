// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhys the Exiled {2}{G}
//! Legendary Creature — Elf Warrior, 3/2
//!
//! Whenever Rhys attacks, you gain 1 life for each Elf you control.
//! {B}, Sacrifice an Elf: Regenerate Rhys.
// End of the generated card header.
// Provisional (unread 787b42eefa8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysTheExiled
    .abilities(&[
        whenever_attacks(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Elf))],
        ))
        .effect(&regenerate(this())),
    ])
    .card();
