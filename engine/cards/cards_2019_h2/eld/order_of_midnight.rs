// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of Midnight {1}{B}
//! Creature — Human Knight, 2/2
//!
//! Flying
//! This creature can't block.
//!
//! Alter Fate {1}{B}
//! Sorcery — Adventure
//!
//! Return target creature card from your graveyard to your hand. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Phase draft 55bad464fb9b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OrderOfMidnight,
    PrintedShape::OrderOfMidnight,
    &[
        Printed::OrderOfMidnight
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Block(Objects::This),
                when: When::Never,
            })]),
        Printed::AlterFate.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
