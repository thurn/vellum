// Generated from the card store by `just card header`: notes go below the end marker.
//! Hound Tamer {2}{G}
//! Creature — Human Werewolf, 3/3
//!
//! Trample
//! {3}{G}: Put a +1/+1 counter on target creature.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Untamed Pup
//! Creature — Werewolf, 4/4
//!
//! Trample
//! Other Wolves and Werewolves you control have trample.
//! {3}{G}: Put a +1/+1 counter on target creature.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread bf0ffb7718d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HoundTamer,
    PrintedShape::HoundTamer,
    &[
        Printed::HoundTamer.keywords(Keywords::TRAMPLE).abilities(&[
            Ability::activated(Cost::mana(mana("{3}{G}")))
                .target(&TargetSpec::creature())
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
            Ability::daybound(),
        ]),
        Printed::UntamedPup.keywords(Keywords::TRAMPLE).abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
            }),
            Ability::activated(Cost::mana(mana("{3}{G}")))
                .target(&TargetSpec::creature())
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
            Ability::nightbound(),
        ]),
    ],
);
