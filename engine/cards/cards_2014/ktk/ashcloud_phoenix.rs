// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashcloud Phoenix {2}{R}{R}
//! Creature — Phoenix, 4/1
//!
//! Flying
//! When this creature dies, return it to the battlefield face down under your control.
//! Morph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, it deals 2 damage to each player.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshcloudPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ReturnFaceDownUnder(
                Objects::TriggeredOnIn(Zone::Graveyard),
                Players::You,
            ),
        ))),
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_player()),
            amount: Amount::Fixed(2),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}{R}")))])
    .card();
