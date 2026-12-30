// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Beast of Mordor {2}{B}{B}
//! Creature — Drake Beast, 3/3
//!
//! Flying
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! Whenever this creature enters or attacks, target opponent loses X life and you gain X life,
//! where X is the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
static DRAIN: Effect = sequence(&[
    Effect::LoseLife {
        player: target_player(),
        amount: COUNTERS,
    },
    Effect::GainLife {
        player: you(),
        amount: COUNTERS,
    },
]);

pub static CARD: CardDef = Printed::FellBeastOfMordor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::devour(1),
        when_enters(&DRAIN)
            .target(&TargetSpec::opponent())
            .where_x(),
        whenever_attacks(&DRAIN)
            .target(&TargetSpec::opponent())
            .where_x()
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAST: &str = Card::FellBeastOfMordor;
    const SWORDS: &str = Card::SwordsToPlowshares;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fell Beast exiled in response drains by the counters it last had")
                .interaction(&[SWORDS])
                .hand(P0, &[BEAST])
                .hand(P1, &[SWORDS])
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Prop::Vanilla,
                    ],
                )
                .battlefield(P1, &[Card::Plains])
                .actions(&[
                    ME.casts(BEAST),
                    Resolve,
                    ME.picks_up_to(Prop::Vanilla),
                    THEM.casts(SWORDS),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.life(19),
                    ME.life(25),
                ]),
        ];
}
