// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Strings {X}{B}
//! Sorcery
//!
//! Return two target creature cards from your graveyard to your hand unless any player pays {X}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulStrings
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&unless_any(
            &return_to_hand(target()),
            each_player(),
            Cost::mana(mana("{X}")),
        ))])
    .card();
