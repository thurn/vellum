// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnoll War Band {5}{R}
//! Creature — Gnoll, 5/5
//!
//! This spell costs {1} less to cast for each opponent who was dealt damage this turn.
//! Menace
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENTS_DAMAGED: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::Compare(
        Amount::Tally(Players::You, Tally::DealtDamage, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = Printed::GnollWarBand
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&OPPONENTS_DAMAGED),
        ))
        .on_the_stack(),
        Ability::myriad(),
    ])
    .card();
