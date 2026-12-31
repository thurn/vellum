// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiend of the Shadows {3}{B}{B}
//! Creature — Vampire Wizard, 3/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player exiles a card from their
//! hand. You may play that card for as long as it remains exiled.
//! Sacrifice a Human: Regenerate this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendOfTheShadows
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose(
                that_player(),
                hand_of(&that_player()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Human,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Fiend of the Shadows lets its controller cast the Lightning Bolt it exiled from a hand",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::Mountain, Card::FiendOfTheShadows])
    .library(P0, &[Card::Island; 20])
    .hand(P1, &[Card::LightningBolt])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::choose(P0, DecisionKind::Attacker, Card::FiendOfTheShadows),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::LightningBolt),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 14,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::FiendOfTheShadows,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: None,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
    ])];
}
