// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of Many Faces {2}{U}{U}
//! Creature — Shapeshifter Cleric, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except if this
//! creature was embalmed, the token has no mana cost, it's white, and it's a Zombie in addition to
//! its other types.
//! Embalm {3}{U}{U}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::VizierOfManyFaces
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            Some(ExceptIx::new(1)),
        ))
        .only_if_embalmed(),
        Ability::embalm(mana("{3}{U}{U}"), 0),
    ])
    .excepts(&[
        EMBALMED,
        CopyException(&[
            CopyChange::WithoutManaCost,
            CopyChange::Colors(ColorWords::new(Colors::WHITE)),
            CopyChange::AddSubtype(Subtype::Zombie),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VIZIER: &str = Card::VizierOfManyFaces;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The embalmed token copies a creature and stays a white Zombie")
                .graveyard(P0, &[VIZIER])
                .battlefield(
                    P0,
                    &[
                        BEARS,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.activates(VIZIER, 1),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.controls(BEARS, 2),
                    ME.has(Zone::Exile, VIZIER, 1),
                ]),
        ];
}
