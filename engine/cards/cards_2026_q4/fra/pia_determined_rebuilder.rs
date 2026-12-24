// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia, Determined Rebuilder {2}{R}
//! Legendary Creature — Human Artificer, 2/2
//!
//! When Pia enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! {5}{R}: Target creature gets +X/+0 until end of turn, where X is the number of artifacts you
//! control.
// End of the generated card header.
// Phase draft d83dade4525b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Pia, Determined Rebuilder
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PiaDeterminedRebuilder
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::mana(mana("{5}{R}")))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&THOPTER]);
