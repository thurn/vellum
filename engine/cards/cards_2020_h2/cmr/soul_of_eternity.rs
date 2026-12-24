// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Eternity {5}{W}{W}
//! Creature — Avatar, */*
//!
//! Soul of Eternity's power and toughness are each equal to your life total.
//! Encore {7}{W}{W} ({7}{W}{W}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 6aac1ebaf623, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfEternity
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Life(Players::You),
                &Amount::Life(Players::You),
            )],
        }),
        Ability::encore(
            mana("{7}{W}{W}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
