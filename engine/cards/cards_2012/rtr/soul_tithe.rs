// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Tithe {1}{W}
//! Enchantment — Aura
//!
//! Enchant nonland permanent
//! At the beginning of the upkeep of enchanted permanent's controller, that player sacrifices it
//! unless they pay {X}, where X is its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulTithe
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(nonland())),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&unless(
            // Named through a filter, so that the enchanted permanent's controller, and not
            // the Aura's, sacrifices it, and only while "that player" controls it (CR 701.21a).
            &if_then(
                Condition::WasControlledBy(Objects::AttachedTo, &Players::ThatPlayer),
                &sacrifice(matching(&Objects::AttachedTo, Filter::Any)),
            ),
            that_player(),
            Cost::part(&CostPart::GenericFor(&Amount::ManaValue(
                Objects::AttachedTo,
            ))),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the enchanted permanent's controller sacrifices it when they decline to pay",
    )
    .at(2, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Plains, Card::Plains])
    .hand(P0, &[Card::SoulTithe])
    .battlefield(P1, &[Card::SerraAngel])
    .actions(&[
        ME.casts(Card::SoulTithe),
        Resolve,
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        ME.has(Zone::Battlefield, Card::SoulTithe, 0),
        THEM.has(Zone::Graveyard, Card::SerraAngel, 1),
    ])];
}
