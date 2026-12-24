// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbor Bandit {2}{B}
//! Creature — Human Rogue, 2/2
//!
//! This creature gets +1/+1 as long as you control an Island.
//! {1}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread e018e9b94b5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarborBandit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
