// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Coat {2}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, cloak the top card of your library, then attach this Equipment to
//! it. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}.
//! Turn it face up any time for its mana cost if it's a creature card.)
//! Equipped creature gets +1/+0 and can't be blocked.
//! {1}{U}: Return this Equipment to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticCoat
    .abilities(&[
        when_enters(&sequence(&[
            Effect::cloak_top(&Players::You, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
