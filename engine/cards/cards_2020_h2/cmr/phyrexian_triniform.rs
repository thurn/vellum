// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Triniform {9}
//! Artifact Creature — Phyrexian Golem, 9/9
//!
//! When this creature dies, create three 3/3 colorless Phyrexian Golem artifact creature tokens.
//! Encore {12} ({12}, Exile this card from your graveyard: For each opponent, create a token copy
//! that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning
//! of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 4b8c3102faa1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Phyrexian Triniform
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::PhyrexianTriniform
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 3)),
        Ability::encore(
            mana("{12}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
