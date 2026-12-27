// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Battle Priest {3}{W}
//! Creature — Human Cleric, 3/2
//!
//! Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Each creature you control with a +1/+1 counter on it has lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanBattlePriest
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIEST: &str = Card::AbzanBattlePriest;
    const BEARS: &str = Card::GrizzlyBears;
    const HEXMAGE: &str = Card::VampireHexmage;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Any +1/+1 counter gives a creature lifelink from Abzan Battle Priest")
            .permanents(
                P0,
                &[
                    Permanent::new(PRIEST).tapped(),
                    Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                ],
            )
            .actions(&[
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
                ME.life(23),
            ]),
        Scenario::new("A creature whose last +1/+1 counter is removed has no lifelink")
            .interaction(&[HEXMAGE])
            .permanents(
                P0,
                &[
                    Permanent::new(PRIEST).tapped(),
                    Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                    Permanent::new(HEXMAGE).tapped(),
                ],
            )
            .actions(&[
                ME.activates(HEXMAGE, 0),
                ME.targets(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.life(20),
            ]),
    ];
}
