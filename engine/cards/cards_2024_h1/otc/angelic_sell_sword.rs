// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Sell-Sword {4}{W}
//! Creature — Angel Mercenary, 4/4
//!
//! Flying, vigilance
//! Whenever this creature or another nontoken creature you control enters, create a 1/1 red
//! Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn.
//! Activate only as a sorcery."
//! Whenever this creature attacks, if its power is 6 or greater, draw a card.
// End of the generated card header.
// Provisional (unread fcba6320079b, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Angelic Sell-Sword
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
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

pub static CARD: CardDef = Printed::AngelicSellSword
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &MERCENARY, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&MERCENARY]);
