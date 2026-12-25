// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Sewer-Witch {3}{B}{B}
//! Creature — Human Warlock, 3/4
//!
//! When this creature enters, create a 1/1 black Rat creature token with "This creature can't
//! block." Then for each Rat you control, create a Wicked Role token attached to that Rat. (If you
//! control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When
//! this token is put into a graveyard, each opponent loses 1 life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

// Token printings as made by: Twisted Sewer-Witch
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::TwistedSewerWitch
    .abilities(&[when_enters(&sequence(&[
        create_tokens(you(), &RAT, 1),
        for_each_object(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Rat), yours()])),
            &Effect::Keyword(&create_role(&WICKED_ROLE, Objects::Each)),
        ),
    ]))])
    .card()
    .creating(&[&RAT, &WICKED_ROLE]);
