// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Engineer {1}{R}
//! Creature — Goblin Artificer, 1/2
//!
//! When this creature enters, you may search your library for an artifact card, put it into your
//! graveyard, then shuffle.
//! {R}, {T}, Sacrifice an artifact: Return target artifact card with mana value 3 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 88ec8964e38e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinEngineer
    .abilities(&[
        when_enters(&may(
            you(),
            &search(you(), Filter::Types(Types::ARTIFACT), Found::IntoGraveyard),
        )),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
