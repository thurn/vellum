// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddleform {1}{U}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, you may have this enchantment become a 3/3 Sphinx
//! creature with flying in addition to its other types until end of turn.
//! {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 47d7d02dd505, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Riddleform
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&may(
            you(),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Sphinx),
                ],
                Duration::EndOfTurn,
            ),
        )),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&scry(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
