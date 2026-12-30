// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Edict {1}{B}
//! Sorcery
//!
//! Target opponent chooses a creature they control. Destroy that creature.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialEdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            destroy(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Imperial Edict destroys the only creature of the targeted opponent")
                .hand(P0, &[Card::ImperialEdict])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::ImperialEdict),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                ]),
        ];
}
