// Generated from the card store by `just card header`: notes go below the end marker.
//! Magitek Infantry {W}
//! Artifact Creature — Robot Soldier, 1/1
//!
//! This creature gets +1/+0 as long as you control another artifact.
//! {2}{W}: Search your library for a card named Magitek Infantry, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagitekInfantry
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&search(
            you(),
            Filter::Named("Magitek Infantry"),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
