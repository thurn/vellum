// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Wall {4}{U}
//! Creature — Wall, 0/4
//!
//! Defender
//! When this creature enters, you may return target instant or sorcery card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 91fde59b8d5b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MnemonicWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
