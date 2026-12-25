// Generated from the card store by `just card header`: notes go below the end marker.
//! Oltec Matterweaver {2}{W}
//! Creature — Human Artificer, 2/4
//!
//! Whenever you cast a creature spell, choose one —
//! • Create a 1/1 colorless Gnome artifact creature token.
//! • Create a token that's a copy of target artifact token you control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oltec Matterweaver
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::OltecMatterweaver
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .choosing(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &GNOME, 1), &[]),
        Mode::new(
            &create_copy(you(), target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]),
            )],
        ),
    ]))])
    .card()
    .creating(&[&GNOME]);
