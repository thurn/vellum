// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Secrets {2}{U}
//! Sorcery
//!
//! This spell costs {1} less to cast if you've committed a crime this turn. (Targeting opponents,
//! anything they control, and/or cards in their graveyards is a crime.)
//! Draw two cards.
// End of the generated card header.
// Provisional (unread c437e2ff46b1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizeTheSecrets
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
