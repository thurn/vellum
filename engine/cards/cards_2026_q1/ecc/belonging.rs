// Generated from the card store by `just card header`: notes go below the end marker.
//! Belonging {5}{W}
//! Creature — Elemental Incarnation, 6/6
//!
//! When this creature enters, create three 1/1 colorless Shapeshifter creature tokens with
//! changeling. (They're every creature type.)
//! Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread aa90f171cd8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Belonging
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::Belonging
    .abilities(&[
        when_enters(&create_tokens(you(), &SHAPESHIFTER, 3)),
        Ability::encore(
            mana("{6}{W}{W}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card()
    .creating(&[&SHAPESHIFTER]);
