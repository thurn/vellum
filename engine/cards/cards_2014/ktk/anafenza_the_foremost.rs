// Generated from the card store by `just card header`: notes go below the end marker.
//! Anafenza, the Foremost {W}{B}{G}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Whenever Anafenza attacks, put a +1/+1 counter on another target tapped creature you control.
//! If a nontoken creature an opponent owns would die or a creature card not on the battlefield
//! would be put into an opponent's graveyard, exile that card instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnafenzaTheForemost
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Tapped,
                    ]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                creature(),
                Filter::Not(&Filter::Token),
                Filter::Owned(&Players::EachOpponent),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Anafenza puts a +1/+1 counter on another tapped creature when she attacks")
            .permanents(
                P0,
                &[
                    Permanent::new(Card::AnafenzaTheForemost),
                    Permanent::new(Prop::Vanilla).tapped(),
                ],
            )
            .actions(&[
                ME.attacks_with(Card::AnafenzaTheForemost),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Card::AnafenzaTheForemost, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Anafenza exiles an opponent's nontoken creature that dies")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::AnafenzaTheForemost,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Murder])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
    ];
}
