// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleak Coven Vampires {3}{B}{B}
//! Creature — Vampire Warrior, 4/3
//!
//! Metalcraft — When this creature enters, if you control three or more artifacts, target player
//! loses 4 life and you gain 4 life.
// End of the generated card header.
// Provisional (unread 1ecd980ffde4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BleakCovenVampires
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 4),
            gain_life(you(), 4),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
