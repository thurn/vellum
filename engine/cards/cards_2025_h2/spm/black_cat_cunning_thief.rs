// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Cat, Cunning Thief {3}{B}{B}
//! Legendary Creature — Human Rogue Villain, 2/3
//!
//! When Black Cat enters, look at the top nine cards of target opponent's library, exile two of
//! them face down, then put the rest on the bottom of their library in a random order. You may play
//! the exiled cards for as long as they remain exiled. Mana of any type can be spent to cast spells
//! this way.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackCatCunningThief
    .abilities(&[when_enters(&sequence(&[
        dig_face_down(you(), &target_player(), 9, 2),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played().any_mana(),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
