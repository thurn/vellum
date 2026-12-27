// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletonize {4}{R}
//! Instant
//!
//! Skeletonize deals 3 damage to target creature. When a creature dealt damage this way dies this
//! turn, create a 1/1 black Skeleton creature token with "{B}: Regenerate this token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Skeletonize
static SKELETON: CardDef = Token::SkeletonToken
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();

pub static CARD: CardDef = Printed::Skeletonize
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                // `Those` are the permanents that were dealt damage.
                delay_with(1, those()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens(you(), &SKELETON, 1)),
    ])
    .card()
    .creating(&[&SKELETON]);
