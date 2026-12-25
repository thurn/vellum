// Generated from the card store by `just card header`: notes go below the end marker.
//! Depose {1}{W/U}
//! Instant
//!
//! Tap target creature.
//! Draw a card.
//!
//! Deploy {2}{W}{U}
//! Instant
//!
//! Create two 1/1 colorless Thopter artifact creature tokens with flying, then you gain 1 life for
//! each creature you control.
// End of the generated card header.
// Provisional (unread e59b5177c969, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Depose // Deploy
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    card_with_shape(
        Card::DeposeDeploy,
        PrintedShape::Depose,
        &[
            Printed::Depose.abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))]),
            Printed::Deploy.abilities(&[Ability::spell()
                .joined(&[vellum_card::Join::Then])
                .effect(&sequence(&[
                    create_tokens(you(), &THOPTER, 2),
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                    },
                ]))]),
        ],
    )
    .creating(&[&THOPTER]);
