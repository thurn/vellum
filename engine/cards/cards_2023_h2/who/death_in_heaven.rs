// Generated from the card store by `just card header`: notes go below the end marker.
//! Death in Heaven {3}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Target player mills two cards, then exiles their graveyard.
//! III — Put all creature cards exiled with this enchantment onto the battlefield face down under
//! your control. They're 2/2 Cyberman artifact creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathInHeaven
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                mill(target_player(), 2),
                exile_linked(cards_in(Zone::Graveyard, &target_player(), Filter::Any)),
            ])),
        Ability::chapter(3).effect(&Effect::put_face_down_as_typed_artifacts(
            matching(&Objects::ExiledWithThis, creature()),
            Subtype::Cyberman,
        )),
    ])
    .card();
