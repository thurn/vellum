// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 21: House Gambit {1}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Discard a card, then draw a card.
//! III — Reveal up to five nonland cards from your hand. For each of those cards that has the same
//! mana value as another card revealed this way, create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::Vault21HouseGambit
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[discard(you(), 1), draw(you(), 1)])),
        Ability::chapters::<3, 3>().effect(&sequence(&[
            Effect::ChooseCards {
                player: Players::You,
                among: cards_in(Zone::Hand, &Players::You, nonland()),
                count: Amount::Fixed(5),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(Objects::Those),
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::MatchingManaValues(&Objects::Those),
                Arrival::NONE,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const VAULT: &str = Card::Vault21HouseGambit;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    const SAGA: &[Permanent] = &[Permanent::new(VAULT).counters(CounterKind::Lore, 2)];

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Vault 21 chapter III makes a Treasure for each revealed card sharing a mana value")
            .permanents(P0, SAGA)
            .hand(P0, &[BEARS, BEARS, BEARS, Prop::Flier, GIANT])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(BEARS),
                ME.picks_up_to(BEARS),
                ME.picks_up_to(Prop::Flier),
                ME.picks_up_to(GIANT),
                ME.controls(TREASURE_TOKEN, 3),
            ]),
        setup("Vault 21 chapter III with no nonland cards makes no Treasure")
            .permanents(P0, SAGA)
            .hand(P0, &[Card::Island])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(TREASURE_TOKEN, 0),
            ]),
    ];
}
