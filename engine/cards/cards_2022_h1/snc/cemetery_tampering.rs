// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Tampering {2}{B}
//! Enchantment
//!
//! Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! At the beginning of your upkeep, you may mill three cards. Then if there are twenty or more
//! cards in your graveyard, you may play the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWENTY_IN_GRAVEYARD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(20),
);

pub static CARD: CardDef = Printed::CemeteryTampering
    .abilities(&[
        Ability::hideaway(5),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &mill(you(), 3)),
            if_then(
                TWENTY_IN_GRAVEYARD,
                &may_play_free(you(), Objects::ExiledWithThis),
            ),
        ])),
    ])
    .card();
