// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Death's Majesty {3}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 5
//!
//! +1: Create a 2/2 black Zombie creature token. Mill two cards.
//! −3: Return target creature card from your graveyard to the battlefield. That creature is a black
//! Zombie in addition to its other colors and types.
//! −7: Destroy all non-Zombie creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Liliana, Death's Majesty
static ZOMBIE: CardDef = Token::ZombieToken.card();

const YOUR_CREATURE_CARD: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::LilianaDeathsMajesty
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            create_tokens(you(), &ZOMBIE, 1),
            mill(you(), 2),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&YOUR_CREATURE_CARD)
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[
                        Modification::AddColors(Colors::BLACK),
                        Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                            Subtype::Zombie,
                        )),
                    ],
                    Duration::Indefinite,
                ),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Zombie)),
        ])))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&ZOMBIE]);
