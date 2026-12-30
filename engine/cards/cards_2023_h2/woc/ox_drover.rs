// Generated from the card store by `just card header`: notes go below the end marker.
//! Ox Drover {3}{W}
//! Creature — Human Peasant, 4/4
//!
//! Vigilance
//! This creature can't be blocked by Oxen.
//! Whenever this creature enters or attacks, target opponent creates a 2/4 white Ox creature token
//! and you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OX: CardDef = Token::OxToken.card();
static DROVE: Effect = sequence(&[create_tokens(target_player(), &OX, 1), draw(you(), 1)]);

pub static CARD: CardDef = Printed::OxDrover
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Ox)),
        )),
        when_enters(&DROVE).target(&TargetSpec::opponent()),
        whenever_attacks(&DROVE)
            .target(&TargetSpec::opponent())
            .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And]),
        Wording::of(2).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&OX]);
