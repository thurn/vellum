// Generated from the card store by `just card header`: notes go below the end marker.
//! Beluna Grandsquall {G}{U}{R}
//! Legendary Creature — Giant Noble, 4/4
//!
//! Trample
//! Permanent spells you cast that have an Adventure cost {1} less to cast.
//!
//! Seek Thrills {2}{G}{U}{R}
//! Instant — Adventure
//!
//! Mill seven cards. Then put all cards that have an Adventure from among the milled cards into
//! your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BelunaGrandsquall,
    PrintedShape::BelunaGrandsquall,
    &[
        Printed::BelunaGrandsquall
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::All(&[Filter::Types(Types::PERMANENT), Filter::HasAdventure]),
                SpellCost::Less(1),
            ))]),
        Printed::SeekThrills.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 7),
            return_to_hand(Objects::Matching(&Objects::Milled, Filter::HasAdventure)),
        ]))]),
    ],
);
