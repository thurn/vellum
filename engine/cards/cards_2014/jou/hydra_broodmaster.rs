// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydra Broodmaster {4}{G}{G}
//! Creature — Hydra, 7/7
//!
//! {X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it
//! becomes monstrous.)
//! When this creature becomes monstrous, create X X/X green Hydra creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hydra Broodmaster
use vellum_card::SizedTokens;

static HYDRA: CardDef = Token::HydraToken.abilities(&[Ability::sized_by_x()]).card();

/// The trigger's X is the X of the monstrosity ability (see CR 701.37c), for both the number
/// of tokens and their size.
static SIZED_HYDRAS: SizedTokens = SizedTokens {
    player: you(),
    token: &HYDRA,
    count: Amount::X,
    size: Amount::X,
};

pub static CARD: CardDef = Printed::HydraBroodmaster
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{X}{G}"))).effect(&Effect::Monstrosity(Amount::X)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .effect(&Effect::CreateSizedTokens(&SIZED_HYDRAS)),
    ])
    .card()
    .creating(&[&HYDRA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BROODMASTER: &str = Card::HydraBroodmaster;
    const HYDRA: &str = "Hydra Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hydra Broodmaster makes two 2/2 Hydras for X of 2")
            .battlefield(
                P0,
                &[
                    BROODMASTER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(BROODMASTER, 0),
                ME.x(2),
                Resolve,
                ME.counters(BROODMASTER, CounterKind::PlusOne, 2),
                Resolve,
                ME.controls(HYDRA, 2),
                ME.token_pt(HYDRA, 2, 2),
            ]),
        // Monstrosity 0 makes the creature monstrous and creates nothing, and a later
        // activation does nothing.
        Scenario::new("Hydra Broodmaster stays monstrous after X of 0")
            .battlefield(
                P0,
                &[
                    BROODMASTER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(BROODMASTER, 0),
                ME.x(0),
                Resolve,
                Resolve,
                ME.controls(HYDRA, 0),
                ME.activates(BROODMASTER, 0),
                ME.x(1),
                Resolve,
                ME.counters(BROODMASTER, CounterKind::PlusOne, 0),
                ME.controls(HYDRA, 0),
            ]),
        // The ruling: the trigger "won't trigger if that creature isn't on the battlefield
        // when its monstrosity ability resolves".
        Scenario::new("Hydra Broodmaster returned in response makes no Hydras")
            .battlefield(
                P0,
                &[
                    BROODMASTER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.activates(BROODMASTER, 0),
                ME.x(2),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, BROODMASTER, 1),
                ME.controls(HYDRA, 0),
            ]),
        // The later activation resolves first, so its X is the one that counts.
        Scenario::new("Hydra Broodmaster takes X from the activation that resolves first")
            .battlefield(
                P0,
                &[
                    BROODMASTER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(BROODMASTER, 0),
                ME.x(2),
                ME.activates(BROODMASTER, 0),
                ME.x(1),
                Resolve,
                Resolve,
                Resolve,
                ME.counters(BROODMASTER, CounterKind::PlusOne, 1),
                ME.controls(HYDRA, 1),
                ME.token_pt(HYDRA, 1, 1),
            ]),
        // X is the activation's, not the number of counters put on the creature.
        Scenario::new("Hydra Broodmaster under Doubling Season makes twice X Hydras of size X")
            .interaction(&[Card::DoublingSeason])
            .battlefield(
                P0,
                &[
                    BROODMASTER,
                    Card::DoublingSeason,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(BROODMASTER, 0),
                ME.x(2),
                Resolve,
                ME.counters(BROODMASTER, CounterKind::PlusOne, 4),
                Resolve,
                ME.controls(HYDRA, 4),
                ME.token_pt(HYDRA, 2, 2),
            ]),
    ];
}
