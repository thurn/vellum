// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Steward of Elements {X}{G}{U}
//! Legendary Planeswalker — Nissa, loyalty X
//!
//! +2: Scry 2.
//! 0: Look at the top card of your library. If it's a land card or a creature card with mana value
//! less than or equal to the number of loyalty counters on Nissa, you may put that card onto the
//! battlefield.
//! −6: Untap up to two target lands you control. They become 5/5 Elemental creatures with flying
//! and haste until end of turn. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "a land card or a creature card with mana value less than or equal to the number of
/// loyalty counters on Nissa".
const LAND_OR_SMALL_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::LAND),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Loyalty)),
        },
    ]),
]);

/// "They become 5/5 Elemental creatures with flying and haste". They're still lands.
const ELEMENTALS: &[Modification] = &[
    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
    Modification::AddTypes(Types::CREATURE),
    Modification::AddSubtype(Subtype::Elemental),
    Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
];

pub static CARD: CardDef = Printed::NissaStewardOfElements
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&scry(you(), 2)),
        Ability::activated(Cost::loyalty(0)).effect(&dig_choose(
            you(),
            1,
            &Choose {
                count: 1,
                up_to: true,
                filter: LAND_OR_SMALL_CREATURE,
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            LibraryRest::Top,
        )),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(target(), ELEMENTALS, Duration::EndOfTurn),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NISSA: &str = Card::NissaStewardOfElements;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("She enters with the X of her spell as loyalty")
                .hand(P0, &[NISSA])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(NISSA),
                    ME.x(3),
                    Resolve,
                    ME.counters(NISSA, CounterKind::Loyalty, 3),
                ]),
        ];
}
