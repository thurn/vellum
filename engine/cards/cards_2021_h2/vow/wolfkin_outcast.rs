// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfkin Outcast {5}{G}
//! Creature — Human Werewolf, 5/4
//!
//! This spell costs {2} less to cast if you control a Wolf or Werewolf.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Wedding Crasher
//! Creature — Werewolf, 6/5
//!
//! Whenever this creature or another Wolf or Werewolf you control dies, draw a card.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WOLF_OR_WEREWOLF_YOURS: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Subtype(Subtype::Werewolf),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = card_with_shape(
    Card::WolfkinOutcast,
    PrintedShape::WolfkinOutcast,
    &[
        Printed::WolfkinOutcast.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::Less(2),
            ))
            .on_the_stack()
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(WOLF_OR_WEREWOLF_YOURS)),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            Ability::daybound(),
        ]),
        Printed::WeddingCrasher.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(WOLF_OR_WEREWOLF_YOURS),
            ))
            .effect(&draw(you(), 1)),
            Ability::nightbound(),
        ]),
    ],
);
