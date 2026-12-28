// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Riteknife {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each blood counter on this Equipment and has "{T}, Sacrifice a
//! creature: Put a blood counter on Rakdos Riteknife."
//! {B}{R}, Sacrifice this Equipment: Target player sacrifices a permanent of their choice for each
//! blood counter on this Equipment.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosRiteknife
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Blood),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
                Modification::grant(0),
            ],
        }),
        Ability::activated(Cost::of(mana("{B}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&Effect::SacrificeChosen {
                player: target_player(),
                filter: Filter::Any,
                count: Amount::Counters(Objects::This, CounterKind::Blood),
                distinct_types: Types::NONE,
                other: false,
            }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&add_counters(Objects::Granter, CounterKind::Blood, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KNIFE: &str = Card::RakdosRiteknife;

    pub const SCENARIOS: &[Scenario] = &[
        // The knife is sacrificed as a cost, so the count is read as it last was.
        Scenario::new("Rakdos Riteknife reads its blood counters after it is sacrificed")
            .permanents(P0, &[Permanent::new(KNIFE).counters(CounterKind::Blood, 2)])
            .battlefield(P0, &[Card::Swamp, Card::Mountain])
            .battlefield(P1, &[Card::GrizzlyBears, Card::SavannahLions])
            .actions(&[
                ME.activates(KNIFE, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Battlefield, Card::GrizzlyBears, 0),
                THEM.has(Zone::Battlefield, Card::SavannahLions, 0),
                ME.has(Zone::Graveyard, KNIFE, 1),
            ]),
    ];
}
