// Generated from the card store by `just card header`: notes go below the end marker.
//! Coveted Prize {4}{B}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! Search your library for a card, put it into your hand, then shuffle. If you have a full party,
//! you may cast a spell with mana value 4 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (unread 3cf72e3e8c3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovetedPrize
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            search(you(), Filter::Any, Found::ItToHand),
            if_then(
                Condition::Compare(
                    Amount::Party(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(4))),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
