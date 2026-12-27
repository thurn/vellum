// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Slash {R}
//! Instant
//!
//! Ferocious — If you control a creature with power 4 or greater, damage can't be prevented this
//! turn.
//! Wild Slash deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEROCIOUS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::WildSlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            if_then(
                FEROCIOUS,
                &change_rule(
                    &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::PreventDamage { combat_only: false },
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
            deal_damage_to_any_target(2),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With ferocious, a later prevention effect stops nothing this turn")
                .interaction(&[Card::SporeFrog])
                .hand(P0, &[Card::WildSlash])
                .permanents(
                    P0,
                    &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 2)],
                )
                .battlefield(P0, &[Card::Mountain])
                .battlefield(P1, &[Card::SporeFrog])
                .actions(&[
                    ME.casts(Card::WildSlash),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.passes(),
                    THEM.passes(),
                    THEM.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    THEM.activates(Card::SporeFrog, 0),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(14),
                ]),
        ];
}
