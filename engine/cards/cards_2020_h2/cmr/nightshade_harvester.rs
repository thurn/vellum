// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Harvester {3}{B}
//! Creature — Elf Shaman, 2/2
//!
//! Whenever a land an opponent controls enters, that player loses 1 life. Put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::NightshadeHarvester
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(that_player(), 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVESTER: &str = Card::NightshadeHarvester;
    const ORRERY: &str = Card::VedalkenOrrery;
    const PLOTTER: &str = Card::VedalkenPlotter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the player who controlled the land as it entered loses the life")
                .interaction(&[ORRERY, PLOTTER])
                .battlefield(
                    P0,
                    &[
                        ORRERY,
                        Card::Swamp,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[HARVESTER, PLOTTER])
                .hand(P1, &[Card::Forest])
                .actions(&[
                    ME.casts(HARVESTER),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.plays(Card::Forest),
                    ME.casts(PLOTTER),
                    Resolve,
                    ME.targets(Card::Island),
                    Resolve,
                    ME.controls(Card::Forest, 1),
                    stack(1),
                    Resolve,
                    THEM.life(19),
                    ME.life(20),
                    ME.counters(HARVESTER, CounterKind::PlusOne, 1),
                ]),
        ];
}
