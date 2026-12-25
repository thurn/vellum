// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma, Angel of Fury {5}{R}{R}{R}
//! Legendary Creature — Angel, 6/6
//!
//! This spell can't be countered.
//! Flying, trample, protection from white and from blue
//! {R}: Akroma gets +1/+0 until end of turn.
//! Morph {3}{R}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn her face up
//! any time for her morph cost.)
// End of the generated card header.
// Provisional (unread f1459005a5a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromaAngelOfFury
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE.union(Colors::BLUE),
            ))],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{R}{R}{R}")))])
    .card();
