// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate Hat {1}{U}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has "Whenever this creature attacks, draw a card, then discard
//! a card."
//! Equip Pirate {1}
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equip Pirate": a Pirate you control.
static PIRATE_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Pirate),
]))];

pub static CARD: CardDef = Printed::PirateHat
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip_quality(&PIRATE_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&sequence(&[
        draw(you(), 1),
        discard(you(), 1),
    ]))])
    .card();
