// Generated from the card store by `just card header`: notes go below the end marker.
//! Bannerhide Krushok {3}{G}
//! Creature — Beast, 4/4
//!
//! Trample
//! Reinforce 2—{1}{G} ({1}{G}, Discard this card: Put two +1/+1 counters on target creature.)
//! Scavenge {5}{G}{G} ({5}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BannerhideKrushok
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::reinforce(2, mana("{1}{G}")),
        Ability::scavenge(mana("{5}{G}{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KRUSHOK: &str = Card::BannerhideKrushok;
    const BEARS: &str = Prop::GreenCreature;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 608.2h: the card is no longer in exile, so its last known power is used.
        Scenario::new("Scavenge still gives four counters after the card leaves exile")
            .interaction(&[Card::PullFromEternity])
            .battlefield(
                P0,
                &[
                    BEARS,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::PullFromEternity])
            .graveyard(P0, &[KRUSHOK])
            .actions(&[
                ME.activates(KRUSHOK, 1),
                ME.has(Zone::Exile, KRUSHOK, 1),
                ME.casts(Card::PullFromEternity),
                Resolve,
                ME.has(Zone::Graveyard, KRUSHOK, 1),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 4),
            ]),
    ];
}
