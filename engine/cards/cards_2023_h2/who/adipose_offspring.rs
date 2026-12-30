// Generated from the card store by `just card header`: notes go below the end marker.
//! Adipose Offspring {3}{W}
//! Creature — Alien, 2/2
//!
//! Emerge {5}{W} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When this creature enters, create a 2/2 white Alien creature token. If this creature's emerge
//! cost was paid, instead create X of those tokens, where X is the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Adipose Offspring
static ALIEN: CardDef = Token::AlienToken.card();

pub static CARD: CardDef = Printed::AdiposeOffspring
    .abilities(&[when_enters(&if_else(
        Condition::Paid(CastingKind::Emerge),
        &create_tokens_arriving(
            you(),
            &ALIEN,
            Amount::Paid(PaidAmount::EmergeToughness),
            Arrival::NONE,
        ),
        &create_tokens(you(), &ALIEN, 1),
    ))])
    .casting(&[CastingOption::emerge(
        mana("{5}{W}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card()
    .creating(&[&ALIEN]);
