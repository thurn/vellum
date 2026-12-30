// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigurd, Jarl of Ravensthorpe {R}{G}{W}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Vigilance, trample, lifelink
//! Boast — {1}: Put a lore counter on target Saga you control or remove one from it. (Activate only
//! if this creature attacked this turn and only once each turn.)
//! Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other
//! target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_SAGA: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::SigurdJarlOfRavensthorpe
    .keywords(
        Keywords::VIGILANCE
            .union(Keywords::TRAMPLE)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_SAGA))
            .effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::PutOrRemoveCounter {
                    on: target(),
                    kind: CounterKind::Lore,
                },
            )))
            .boast(),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::Lore), vellum_card::Subject::A(YOUR_SAGA))
                    .whose(Players::You)
            },
        )
        .target(&TargetSpec::creature().other().optional())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
