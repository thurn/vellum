// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Intervention {1}{W}
//! Instant
//!
//! Target creature or planeswalker you control gains protection from colorless or from the color of
//! your choice until end of turn. If it's a creature, put a +1/+1 counter on it. (It can't be
//! blocked, targeted, dealt damage, enchanted, or equipped by anything with that quality.)
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(
                    Protection::ColorlessOrChosenColor,
                )],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), Filter::Types(Types::CREATURE)),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INTERVENTION: &str = Card::AngelicIntervention;

    /// P0 can cast the spell on their one creature.
    const CASTING: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
        .hand(P0, &[INTERVENTION]);

    pub const SCENARIOS: &[Scenario] = &[
        // The spell is white too, and its target is checked only as it begins to resolve
        // ([CR 608.2b]), so the creature still gets its counter.
        //
        // [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
        CASTING
            .titled("protection from white doesn't stop the counter")
            .actions(&[
                ME.casts(INTERVENTION),
                ME.chooses_color(Colors::WHITE),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        CASTING
            .titled("a creature may gain protection from colorless")
            .actions(&[
                ME.casts(INTERVENTION),
                ME.chooses_named("Colorless"),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
    ];
}
