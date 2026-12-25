// Generated from the card store by `just card header`: notes go below the end marker.
//! Korvold and the Noble Thief {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana
//! of any color.")
//! III — Exile the top three cards of target opponent's library. You may play those cards this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KorvoldAndTheNobleThief
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 3)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card()
    .creating(&[&TREASURE]);
