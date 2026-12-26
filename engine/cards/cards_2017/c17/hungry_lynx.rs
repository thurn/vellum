// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Lynx {1}{G}
//! Creature — Cat, 2/2
//!
//! Cats you control have protection from Rats. (They can't be blocked, targeted, or dealt damage by
//! Rats.)
//! At the beginning of your end step, target opponent creates a 1/1 black Rat creature token with
//! deathtouch.
//! Whenever a Rat dies, put a +1/+1 counter on each Cat you control.
// End of the generated card header.
// Provisional (unread 3c8137e86137, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hungry Lynx
use vellum_card::SpecIx;
static RAT: CardDef = Token::RatToken.keywords(Keywords::DEATHTOUCH).card();

pub static CARD: CardDef = Printed::HungryLynx
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Cat),
            ])),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Rat),
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(Players::Target(SpecIx::new(0)), &RAT, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Rat)),
                )
            },
        )
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cat),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&RAT]);
