// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsoaked Champion {B}
//! Creature — Human Warrior, 2/1
//!
//! This creature can't block.
//! Raid — {1}{B}: Return this card from your graveyard to the battlefield. Activate only if you
//! attacked this turn.
// End of the generated card header.
// Provisional (unread 54b8ab4729a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodsoakedChampion
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
