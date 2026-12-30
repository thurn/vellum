// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Talent {1}{G}{G}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[+1]: Look at the top four cards of your library. You may reveal a
//! creature or land card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order."
//! Whenever a nontoken creature you control enters, put a loyalty counter on enchanted
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ViviensTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::Loyalty,
            1,
        )),
    ])
    .grants(&[Ability::activated(Cost::loyalty(1)).effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
