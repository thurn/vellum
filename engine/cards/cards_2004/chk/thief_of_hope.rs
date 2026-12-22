// Generated from the card store by `just card header`: notes go below the end marker.
//! Thief of Hope {2}{B}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain 1 life.
//! Soulshift 2 (When this creature dies, you may return target Spirit card with mana value 2 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft cebef1b921f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThiefOfHope
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ])),
        Ability::soulshift(2),
    ])
    .card();
