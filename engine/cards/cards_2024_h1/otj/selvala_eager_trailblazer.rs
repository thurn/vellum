// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala, Eager Trailblazer {2}{G}{W}
//! Legendary Creature — Elf Scout, 4/5
//!
//! Vigilance
//! Whenever you cast a creature spell, create a 1/1 red Mercenary creature token with "{T}: Target
//! creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
//! {T}: Choose a color. Add one mana of that color for each different power among creatures you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Selvala, Eager Trailblazer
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

pub static CARD: CardDef = Printed::SelvalaEagerTrailblazer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &MERCENARY, 1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Distinct(
                Quality::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ))],
        ),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
