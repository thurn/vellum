// Generated from the card store by `just card header`: notes go below the end marker.
//! Piper of the Swarm {1}{B}
//! Creature — Human Warlock, 1/3
//!
//! Rats you control have menace.
//! {1}{B}, {T}: Create a 1/1 black Rat creature token.
//! {2}{B}{B}, {T}, Sacrifice three Rats: Gain control of target creature.
// End of the generated card header.
// Provisional (unread 9696610d9033, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Piper of the Swarm
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::PiperOfTheSwarm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Rat),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &RAT,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_n(Filter::Subtype(Subtype::Rat), 3),
            ],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .card()
    .creating(&[&RAT]);
