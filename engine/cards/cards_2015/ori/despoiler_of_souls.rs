// Generated from the card store by `just card header`: notes go below the end marker.
//! Despoiler of Souls {B}{B}
//! Creature — Horror, 3/1
//!
//! This creature can't block.
//! {B}{B}, Exile two other creature cards from your graveyard: Return this card from your graveyard
//! to the battlefield.
// End of the generated card header.
// Provisional (unread bb8f8337c351, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DespoilerOfSouls
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{B}{B}"),
            &[CostPart::exile_other(
                2,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card();
