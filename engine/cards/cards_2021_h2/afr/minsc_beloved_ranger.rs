// Generated from the card store by `just card header`: notes go below the end marker.
//! Minsc, Beloved Ranger {R}{G}{W}
//! Legendary Creature — Human Ranger, 3/3
//!
//! When Minsc enters, create Boo, a legendary 1/1 red Hamster creature token with trample and
//! haste.
//! {X}: Until end of turn, target creature you control has base power and toughness X/X and becomes
//! a Giant in addition to its other types. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 0dd5acab7e01, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Minsc, Beloved Ranger
static BOO: CardDef = Token::Boo
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::MinscBelovedRanger
    .abilities(&[
        when_enters(&create_tokens(you(), &BOO, 1)),
        Ability::activated(Cost::mana(mana("{X}")))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::X, &Amount::X),
                    Modification::AddSubtype(Subtype::Giant),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&BOO]);
