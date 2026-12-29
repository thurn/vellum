// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master of Keys {X}{W}{U}{B}
//! Legendary Enchantment Creature — Horror, 3/3
//!
//! Flying
//! When The Master of Keys enters, put X +1/+1 counters on it and mill twice X cards.
//! Each enchantment card in your graveyard has escape. The escape cost is equal to the card's mana
//! cost plus exile three other cards from your graveyard. (You may cast cards from your graveyard
//! for their escape cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMasterOfKeys
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            Effect::Mill {
                player: you(),
                count: Amount::Times(2, &Amount::X),
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                yours(),
                Filter::InZone(Zone::Graveyard),
            ])),
            condition: None,
            modifications: &[Modification::GrantEscape],
        }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
