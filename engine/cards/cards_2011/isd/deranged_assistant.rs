// Generated from the card store by `just card header`: notes go below the end marker.
//! Deranged Assistant {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}, Mill a card: Add {C}. (Activate only as an instant. To mill a card, put the top card of
//! your library into your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DerangedAssistant
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Mill(1)])).effect(
            &add_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed(1)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Deranged Assistant activated in response to a spell adds {C} on resolution")
            .battlefield(
                P0,
                &[
                    Card::DerangedAssistant,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Prop::UntargetedSpell])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                ME.activates(Card::DerangedAssistant, 0),
                stack(2),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.mana(ManaColor::Colorless, 0),
                Resolve,
                ME.mana(ManaColor::Colorless, 1),
                stack(1),
            ]),
        Scenario::new("Deranged Assistant cannot activate with an empty library")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::DerangedAssistant])
            .hand(P0, &[Card::Plains])
            .library(P0, &[])
            .actions(&[ME.can_activate(Card::DerangedAssistant, false)]),
        Scenario::new("Stifle counters Deranged Assistant's ability after its card is milled")
            .interaction(&[Card::Stifle])
            .battlefield(P0, &[Card::DerangedAssistant])
            .library(P0, &[Card::Plains, Card::Island])
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[Card::Stifle])
            .actions(&[
                ME.activates(Card::DerangedAssistant, 0),
                THEM.casts(Card::Stifle),
                stack(0),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.mana(ManaColor::Colorless, 0),
                THEM.has(Zone::Graveyard, Card::Stifle, 1),
            ]),
    ];
}
