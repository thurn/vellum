// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya's Ghostform {B}
//! Enchantment — Aura
//!
//! Enchant creature or planeswalker you control
//! When enchanted permanent dies or is put into exile, return that card to the battlefield under
//! your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KayasGhostform
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ]),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::DiesOrExiled,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            that_card_where_it_went(),
            you(),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORM: &str = Card::KayasGhostform;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kaya's Ghostform returns a creature that died")
            .interaction(&[Card::Murder])
            .hand(P0, &[FORM, Card::Murder])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(FORM),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, FORM, 1),
            ]),
        Scenario::new("Kaya's Ghostform returns a creature that was exiled")
            .interaction(&[Card::SwordsToPlowshares])
            .hand(P0, &[FORM, Card::SwordsToPlowshares])
            .battlefield(P0, &[Prop::Vanilla, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(FORM),
                Resolve,
                ME.casts(Card::SwordsToPlowshares),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, FORM, 1),
            ]),
    ];
}
