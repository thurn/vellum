// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Whisperer {4}{G}
//! Creature — Elf Soldier, 2/2
//!
//! This creature gets +2/+2 for each face-down creature on the battlefield.
//! Morph {3}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 1af9adad12a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalWhisperer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                    Filter::FaceDown,
                ]))),
            ),
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                    Filter::FaceDown,
                ]))),
            ),
            PtSigns::Plus,
        )],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{G}")))])
    .card();
