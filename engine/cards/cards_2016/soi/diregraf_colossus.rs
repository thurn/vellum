// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Colossus {2}{B}
//! Creature — Zombie Giant, 2/2
//!
//! This creature enters with a +1/+1 counter on it for each Zombie card in your graveyard.
//! Whenever you cast a Zombie spell, create a tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Diregraf Colossus
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::DiregrafColossus
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Zombie),
            )),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Zombie),
        ))
        .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COLOSSUS: &str = Card::DiregrafColossus;
    const CORPSE: &str = Card::WalkingCorpse;
    // A creature card and an instant card with changeling, each a Zombie card.
    const SWAP: &str = Card::CribSwap;
    const SHOCK: &str = Card::Shock;
    const REANIMATE: &str = Card::Reanimate;

    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Diregraf Colossus enters with no counters for no Zombie cards")
            .interaction(&[CORPSE])
            .hand(P0, &[COLOSSUS])
            .battlefield(P0, LANDS)
            .graveyard(P1, &[CORPSE])
            .actions(&[
                ME.casts(COLOSSUS),
                Resolve,
                ME.counters(COLOSSUS, CounterKind::PlusOne, 0),
                ME.pt(COLOSSUS, 2, 2),
            ]),
        Scenario::new("Diregraf Colossus counts two Zombie cards in your graveyard")
            .interaction(&[CORPSE, SWAP])
            .hand(P0, &[COLOSSUS])
            .battlefield(P0, LANDS)
            .graveyard(P0, &[CORPSE, SWAP])
            .actions(&[
                ME.casts(COLOSSUS),
                Resolve,
                ME.counters(COLOSSUS, CounterKind::PlusOne, 2),
                ME.pt(COLOSSUS, 4, 4),
            ]),
        Scenario::new("Diregraf Colossus entering from your graveyard counts itself")
            .interaction(&[CORPSE, REANIMATE])
            .hand(P0, &[REANIMATE])
            .battlefield(P0, &[Card::Swamp])
            .graveyard(P0, &[COLOSSUS, CORPSE])
            .actions(&[
                ME.casts(REANIMATE),
                ME.targets(COLOSSUS),
                Resolve,
                ME.counters(COLOSSUS, CounterKind::PlusOne, 2),
            ]),
        // The count is taken as it enters, not as it is cast.
        Scenario::new("Diregraf Colossus counts the graveyard as it enters")
            .interaction(&[CORPSE, SHOCK])
            .hand(P0, &[COLOSSUS, SHOCK])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    CORPSE,
                ],
            )
            .actions(&[
                ME.casts(COLOSSUS),
                ME.casts(SHOCK),
                ME.targets(CORPSE),
                Resolve,
                Resolve,
                ME.counters(COLOSSUS, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Diregraf Colossus makes a tapped Zombie for a Zombie spell")
            .interaction(&[CORPSE])
            .hand(P0, &[CORPSE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, COLOSSUS])
            .actions(&[
                ME.casts(CORPSE),
                Resolve,
                ME.controls("Zombie Token", 1),
                ME.tapped("Zombie Token", 1),
            ]),
    ];
}
