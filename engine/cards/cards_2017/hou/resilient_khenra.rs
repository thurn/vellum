// Generated from the card store by `just card header`: notes go below the end marker.
//! Resilient Khenra {1}{G}
//! Creature — Jackal Wizard, 2/2
//!
//! When this creature enters, you may have target creature get +X/+X until end of turn, where X is
//! this creature's power.
//! Eternalize {4}{G}{G} ({4}{G}{G}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Jackal Wizard with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread 6ea1d4bc07c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResilientKhenra
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Power(Objects::This),
                        &Amount::Power(Objects::This),
                    )],
                    Duration::EndOfTurn,
                ),
            )),
        Ability::eternalize(mana("{4}{G}{G}"), 0),
    ])
    .excepts(&[ETERNALIZED])
    .card();
