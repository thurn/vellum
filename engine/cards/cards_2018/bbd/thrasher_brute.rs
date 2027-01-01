// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrasher Brute {3}{B}
//! Creature — Orc Warrior, 4/3
//!
//! Whenever this creature or another Warrior your team controls enters, target opponent loses 1
//! life and you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const WARRIOR_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Warrior),
        your_teams(),
    ])),
);

pub static CARD: CardDef = Printed::ThrasherBrute
    .abilities(&[Ability::triggered(&WARRIOR_ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRUTE: &str = Card::ThrasherBrute;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Thrasher Brute drains only the targeted opponent")
                .seats(3)
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P0, &[BRUTE])
                .actions(&[
                    ME.casts(BRUTE),
                    Resolve,
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(19),
                    Player(P2).life(20),
                    ME.life(21),
                ]),
        ];
}
