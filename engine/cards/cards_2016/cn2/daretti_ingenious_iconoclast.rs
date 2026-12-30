// Generated from the card store by `just card header`: notes go below the end marker.
//! Daretti, Ingenious Iconoclast {1}{B}{R}
//! Legendary Planeswalker — Daretti, loyalty 3
//!
//! +1: Create a 1/1 colorless Construct artifact creature token with defender.
//! −1: You may sacrifice an artifact. If you do, destroy target artifact or creature.
//! −6: Choose target artifact card in a graveyard or artifact on the battlefield. Create three
//! tokens that are copies of it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Daretti, Ingenious Iconoclast
static CONSTRUCT: CardDef = Token::ConstructTokenC11.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::DarettiIngeniousIconoclast
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &CONSTRUCT, 1)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
                ),
                if_then(Condition::Did, &destroy(target())),
            ])),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrGraveyardCard,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&create_copies_arriving(
                you(),
                target(),
                Amount::Fixed(3),
                None,
                &Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
