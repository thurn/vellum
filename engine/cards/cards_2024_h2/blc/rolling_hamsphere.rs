// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Hamsphere {7}
//! Artifact — Vehicle, 4/4
//!
//! This Vehicle gets +1/+1 for each Hamster you control.
//! Whenever this Vehicle attacks, create three 1/1 red Hamster creature tokens, then it deals X
//! damage to any target, where X is the number of Hamsters you control.
//! Crew 3
// End of the generated card header.
// Provisional (unread b4430f5927c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rolling Hamsphere
use vellum_card::SpecIx;
static HAMSTER: CardDef = Token::HamsterToken.card();

pub static CARD: CardDef = Printed::RollingHamsphere
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Hamster),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Hamster),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                create_tokens(you(), &HAMSTER, 3),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Hamster),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
        Ability::crew(3),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&HAMSTER]);
