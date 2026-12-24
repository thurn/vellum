// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiled Crypt {3}{B}
//! Enchantment — Room
//!
//! Whenever one or more cards leave your graveyard, create a 2/2 black Horror enchantment creature
//! token. This ability triggers only once each turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Cadaver Lab {B}
//! Enchantment — Room
//!
//! When you unlock this door, return target creature card from your graveyard to your hand.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::HorrorToken.card();

pub static CARD: CardDef = room(&doors(
    Card::DefiledCryptCadaverLab,
    &halves(
        Printed::DefiledCrypt.abilities(&[Ability::triggered(
            &Trigger::leaves_graveyard(Players::You, Filter::Any).batched(),
        )
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &HORROR, 1))]),
        Printed::CadaverLab.abilities(&[when_unlocked(&return_to_hand(target())).target(
            &TargetSpec::graveyard_card(Filter::All(&[creature(), yours()])),
        )]),
    ),
))
.creating(&[&HORROR]);
