// Generated from the card store by `just card header`: notes go below the end marker.
//! Pure Energy {1}{W}
//! Sorcery
//!
//! Distribute two +1/+1 counters among one or two target creatures.
//! Beam me up {2}{W} (You may cast this card from your graveyard for {2}{W} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PureEnergy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&distribute_counters(CounterKind::PlusOne, 2))])
    .casting(&[CastingOption::beam_me_up(mana("{2}{W}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::PureEnergy;
    const BEAR: &str = Prop::Vanilla;
    const GEIST: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the counter of a creature returned to beam it up is lost")
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains, BEAR, GEIST])
                .graveyard(P0, &[SPELL])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: SPELL,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.target_count(2),
                    ME.targets(BEAR),
                    ME.picks(BEAR),
                    ME.has(Zone::Hand, BEAR, 1),
                    Resolve,
                    ME.counters(GEIST, CounterKind::PlusOne, 1),
                    ME.has(Zone::Exile, SPELL, 1),
                ]),
        ];
}
