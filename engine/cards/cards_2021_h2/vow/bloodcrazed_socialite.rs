// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcrazed Socialite {3}{B}
//! Creature — Vampire, 3/3
//!
//! Menace
//! When this creature enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
//! Whenever this creature attacks, you may sacrifice a Blood token. If you do, it gets +2/+2 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodcrazedSocialite
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&create_tokens(you(), &BLOOD, 1)),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
                    1,
                ),
            ),
            if_then(
                Condition::Did,
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BLOOD]);
