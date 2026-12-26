// Generated from the card store by `just card header`: notes go below the end marker.
//! Froghemoth {3}{G}{G}
//! Creature — Frog Horror, 4/4
//!
//! Trample, haste
//! Whenever this creature deals combat damage to a player, exile up to that many target cards from
//! their graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way.
//! You gain 1 life for each noncreature card exiled this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILED_CREATURES: Objects =
    matching(&Objects::ExiledThisWay, Filter::Types(Types::CREATURE));
static EXILED_NONCREATURES: Objects = matching(
    &Objects::ExiledThisWay,
    Filter::Not(&Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::Froghemoth
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::up_to_carried(TargetKind::GraveyardCard, Filter::Any)
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                exile(target()),
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&EXILED_CREATURES),
                },
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Count(&EXILED_NONCREATURES),
                },
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FROG: &str = Card::Froghemoth;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Froghemoth grows for a creature card and gains life for a land card")
                .battlefield(P0, &[FROG])
                .graveyard(P1, &[Prop::Vanilla, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(FROG),
                    ME.target_count(2),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.counters(FROG, CounterKind::PlusOne, 1),
                    THEM.has(Zone::Exile, Card::Island, 1),
                    ME.life(21),
                ]),
        ];
}
