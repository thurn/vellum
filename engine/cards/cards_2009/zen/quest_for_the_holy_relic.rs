// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Holy Relic {W}
//! Enchantment
//!
//! Whenever you cast a creature spell, you may put a quest counter on this enchantment.
//! Remove five quest counters from this enchantment and sacrifice it: Search your library for an
//! Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuestForTheHolyRelic
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 5),
            CostPart::SACRIFICE,
        ]))
        .effect(&sequence(&[
            search(
                you(),
                Filter::Subtype(Subtype::Equipment),
                Found::KeepWithoutShuffle,
            ),
            put_onto_attached(
                &onto_battlefield(those()),
                &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            shuffle(you()),
        ])),
    ])
    .card();
