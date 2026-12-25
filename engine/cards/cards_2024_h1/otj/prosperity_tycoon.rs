// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperity Tycoon {3}{W}
//! Creature — Human Noble, 4/2
//!
//! When this creature enters, create a 1/1 red Mercenary creature token with "{T}: Target creature
//! you control gets +1/+0 until end of turn. Activate only as a sorcery."
//! {2}, Sacrifice a token: This creature gains indestructible until end of turn. Tap it. (Damage
//! and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// The 1/1 red Mercenary creature token.
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::ProsperityTycoon
    .abilities(&[
        when_enters(&create_tokens(you(), &MERCENARY, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(Filter::Token)])).effect(
            &sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Tap(this()),
            ]),
        ),
    ])
    .card()
    .creating(&[&MERCENARY]);
