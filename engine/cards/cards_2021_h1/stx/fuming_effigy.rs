// Generated from the card store by `just card header`: notes go below the end marker.
//! Fuming Effigy {3}{R}
//! Creature — Spirit, 4/3
//!
//! Whenever one or more cards leave your graveyard, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 2c611f6391dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FumingEffigy
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Fuming Effigy triggers when collecting evidence exiles cards from the graveyard",
    )
    .interaction(&[Card::AxebaneFerox, Card::Murder])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Fuming Effigy"])
    .hand(P0, &["Murder"])
    .graveyard(
        P0,
        &[
            "Mons's Goblin Raiders",
            "Mons's Goblin Raiders",
            "Mons's Goblin Raiders",
            "Mons's Goblin Raiders",
        ],
    )
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Axebane Ferox"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Murder"),
        Action::choose(P0, DecisionKind::Target, "Axebane Ferox"),
        Action::choose(P0, DecisionKind::ChooseUpTo, "Mons's Goblin Raiders"),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Murder"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some("Mons's Goblin Raiders"),
            count: 4,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: "Axebane Ferox",
            count: 0,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 19,
        }),
    ])];
}
