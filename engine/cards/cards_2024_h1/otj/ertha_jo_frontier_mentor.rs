// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertha Jo, Frontier Mentor {2}{R}{W}
//! Legendary Creature — Kor Advisor, 2/4
//!
//! When Ertha Jo enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you
//! control gets +1/+0 until end of turn. Activate only as a sorcery."
//! Whenever you activate an ability that targets a creature or player, copy that ability. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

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

pub static CARD: CardDef = Printed::ErthaJoFrontierMentor
    .abilities(&[
        when_enters(&create_tokens(you(), &MERCENARY, 1)),
        Ability::triggered(&Trigger::activates_targeting(
            you(),
            &Recipients::Both(Players::EachPlayer, permanents(creature())),
        ))
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card()
    .creating(&[&MERCENARY]);
