// Generated from the card store by `just card header`: notes go below the end marker.
//! Miles Morales {1}{G}
//! Legendary Creature — Human Citizen Hero, 1/2
//!
//! When Miles Morales enters, put a +1/+1 counter on each of up to two target creatures.
//! {3}{R}{G}{W}: Transform Miles Morales. Activate only as a sorcery.
//!
//! Ultimate Spider-Man {3}{R}{G}{W}
//! Legendary Creature — Spider Human Hero, 4/3
//!
//! First strike, haste
//! Camouflage — {2}: Put a +1/+1 counter on Ultimate Spider-Man. He gains hexproof and becomes
//! colorless until end of turn.
//! Whenever you attack, double the number of each kind of counter on each Spider and legendary
//! creature you control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MilesMorales,
    PrintedShape::MilesMorales,
    &[
        Printed::MilesMorales.abilities(&[
            when_enters(&add_counters(target(), CounterKind::PlusOne, 1))
                .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature())),
            Ability::activated(Cost::mana(mana("{3}{R}{G}{W}")))
                .effect(&transform(this()))
                .as_a_sorcery(),
        ]),
        Printed::UltimateSpiderMan
            .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
            .abilities(&[
                Ability::activated(Cost::mana(mana("{2}"))).effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    modify(
                        this(),
                        &[
                            Modification::AddKeywords(Keywords::HEXPROOF),
                            Modification::SetColors(Colors::NONE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ])),
                Ability::triggered(&Trigger::attack(Players::You)).effect(
                    &double_each_kind_of_counter(permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Spider),
                            Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), creature()]),
                        ]),
                        yours(),
                    ]))),
                ),
            ])
            .flavor_words(&[FlavorWord::new(0, "Camouflage")]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MILES: &str = Card::MilesMorales;
    const ULTIMATE: &str = Card::UltimateSpiderMan;
    const PLUS: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Miles transforms and keeps his counter")
        .permanents(
            P0,
            &[
                Permanent::new(MILES).counters(PLUS, 1),
                Permanent::new(Card::Mountain),
                Permanent::new(Card::Forest),
                Permanent::new(Card::Plains),
                Permanent::new(Card::Plains),
                Permanent::new(Card::Plains),
                Permanent::new(Card::Plains),
            ],
        )
        .actions(&[
            ME.activates(MILES, 1),
            Resolve,
            ME.pt(ULTIMATE, 5, 4),
            ME.counters(ULTIMATE, PLUS, 1),
        ])];
}
