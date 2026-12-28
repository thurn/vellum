// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Bloomsage {2}{G}
//! Creature — Dryad Druid, 2/2
//!
//! At the beginning of your end step, put a +1/+1 counter on target creature you control. Then if
//! that creature has power 7 or greater, this creature becomes prepared. (While it's prepared, you
//! may cast a copy of its spell. Doing so unprepares it.)
//!
//! Channel {G}{G}
//! Sorcery
//!
//! Until end of turn, any time you could activate a mana ability, you may pay 1 life. If you do,
//! add {C}.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of your end step, put a +1/+1 counter on target creature you control. Then if
/// that creature has power 7 or greater, this creature becomes prepared."
const GROWS: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
    .target(&TargetSpec::permanent(creature_you_control()))
    .effect(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        if_then(Condition::Is(target(), power_at_least(7)), &prepare(this())),
    ]));

pub static CARD: CardDef = card_with_shape(
    Card::YavimayaBloomsageChannel,
    PrintedShape::YavimayaBloomsage,
    &[
        Printed::YavimayaBloomsage.abilities(&[GROWS]),
        Printed::Channel.abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::PayLifeForMana {
                    life: 1,
                    color: ManaColor::Colorless,
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))]),
    ],
);
