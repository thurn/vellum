// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Graverobber {1}{B}
//! Creature — Rat Rogue, 2/1
//!
//! {1}{B}: Exile target card from an opponent's graveyard. If no cards are in that graveyard, flip
//! this creature.
//!
//! Nighteyes the Desecrator
//! Legendary Creature — Rat Wizard, 4/2
//!
//! {4}{B}: Put target creature card from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OWNER: Players = owner_of(target());

pub static CARD: CardDef = card_with_shape(
    Card::NezumiGraverobber,
    PrintedShape::NezumiGraverobber,
    &[
        Printed::NezumiGraverobber.abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Compare(
                        Amount::Count(&graveyard_of(&OWNER)),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &flip(this()),
                ),
            ]))]),
        Printed::NighteyesTheDesecrator.abilities(&[Ability::activated(Cost::mana(mana(
            "{4}{B}",
        )))
        .target(&TargetSpec::graveyard_card(creature()))
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            target(),
            you(),
        )))]),
    ],
);
