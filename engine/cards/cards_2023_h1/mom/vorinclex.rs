// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorinclex {3}{G}{G}
//! Legendary Creature — Phyrexian Praetor, 6/6
//!
//! Reach, trample
//! When Vorinclex enters, search your library for up to two Forest cards, reveal them, put them
//! into your hand, then shuffle.
//! {6}{G}{G}: Exile Vorinclex, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//!
//! The Grand Evolution
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Mill ten cards. Put up to two creature cards from among the milled cards onto the
//! battlefield.
//! II — Distribute seven +1/+1 counters among any number of target creatures you control.
//! III — Until end of turn, creatures you control gain "{1}: This creature fights target creature
//! you don't control." Exile this Saga, then return it to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{1}: This creature fights target creature you don't control."
const FIGHT: Ability = Ability::activated(Cost::mana(mana("{1}")))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Whose(&Players::You)),
    ])))
    .effect(&fight(this(), target()));

pub static CARD: CardDef = card_with_shape(
    Card::Vorinclex,
    PrintedShape::Vorinclex,
    &[
        Printed::Vorinclex
            .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
            .abilities(&[
                when_enters(&Effect::Search {
                    player: Players::You,
                    filter: Filter::Subtype(Subtype::Forest),
                    count: Amount::Fixed(2),
                    found: Found::RevealToHand,
                }),
                Ability::activated(Cost::mana(mana("{6}{G}{G}")))
                    .as_a_sorcery()
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ]),
        Printed::TheGrandEvolution
            .abilities(&[
                Ability::chapter(1).effect(&sequence(&[
                    mill(you(), 10),
                    Effect::ChooseCards {
                        player: you(),
                        among: Objects::Matching(&those(), Filter::Types(Types::CREATURE)),
                        count: Amount::Fixed(2),
                        limit: PickLimit::UpTo,
                        prompt: Prompt::new(Purpose::Choose)
                            .places(Place::Battlefield, Place::None),
                    },
                    put_onto_battlefield(&onto_battlefield(those())),
                ])),
                Ability::chapter(2)
                    .target(
                        &TargetSpec::one(
                            TargetKind::Permanent,
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]),
                        )
                        .range(0, 7),
                    )
                    .effect(&distribute_counters(CounterKind::PlusOne, 7)),
                Ability::chapter(3).effect(&sequence(&[
                    modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        &[Modification::grant(0)],
                        Duration::EndOfTurn,
                    ),
                    exile(this()),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ])),
            ])
            .grants(&[FIGHT]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
