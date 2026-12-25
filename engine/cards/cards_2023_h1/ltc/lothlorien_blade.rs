// Generated from the card store by `just card header`: notes go below the end marker.
//! Lothlórien Blade {3}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, it deals damage equal to its power to target creature
//! defending player controls.
//! Equip Elf {2}
//! Equip {5}
// End of the generated card header.
// Provisional (unread 45322861e9a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Equip Elf": a Elf you control.
static ELF_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Elf),
]))];

pub static CARD: CardDef = Printed::LothlorienBlade
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&damage_from(
            that_card(),
            &Recipients::Permanents(target()),
            Amount::Power(that_card()),
        )),
        Ability::equip_quality(&ELF_YOU_CONTROL, mana("{2}")),
        Ability::equip(mana("{5}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
