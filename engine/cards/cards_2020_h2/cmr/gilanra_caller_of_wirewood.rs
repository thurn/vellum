// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilanra, Caller of Wirewood {2}{G}
//! Legendary Creature — Elf Druid, 1/2
//!
//! {T}: Add {G}. When you spend this mana to cast a spell with mana value 6 or greater, draw a
//! card.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Mana that draws a card when it casts a spell with mana value 6 or greater.
static BIG_SPELL_DRAWS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: mana_value_at_least(6),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::GilanraCallerOfWirewood
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&BIG_SPELL_DRAWS),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(1).says_you_spend()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Gilanra's mana spent on a spell of mana value six or greater draws a card",
    )
    .interaction(&[Card::AngelOfDeliverance])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::GilanraCallerOfWirewood,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .hand(P0, &[Card::AngelOfDeliverance])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::AngelOfDeliverance),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Stack { count: 2 }),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::AngelOfDeliverance,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: None,
            count: 1,
        }),
    ])];
}
