// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Chitterlord {4}{R}{R}
//! Creature — Ogre Warrior, 6/5
//!
//! Menace
//! Whenever this creature enters or attacks, create two 1/1 black Rat creature tokens with "This
//! token can't block." Then if you control five or more Rats, each Rat you control gets +2/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ogre Chitterlord
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
static PAIRED_EFFECT_1: Effect = sequence(&[
    create_tokens(you(), &RAT, 2),
    if_then(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Rat),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(5),
        ),
        &modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Rat),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
    ),
]);

pub static CARD: CardDef = Printed::OgreChitterlord
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
    ])
    .card()
    .creating(&[&RAT]);
