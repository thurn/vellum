// Generated from the card store by `just card header`: notes go below the end marker.
//! The War in Heaven {3}{B}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You draw three cards and you lose 3 life.
//! II — Mill three cards.
//! III — Choose up to three target creature cards with total mana value 8 or less in your
//! graveyard. Return each of them to the battlefield with a necrodermis counter on it. They're
//! artifacts in addition to their other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWarInHeaven
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[draw(you(), 3), lose_life(you(), 3)])),
        Ability::chapter(2).effect(&mill(you(), 3)),
        Ability::chapter(3)
            .target(
                &TargetSpec::up_to(
                    3,
                    TargetKind::GraveyardCard,
                    Filter::All(&[creature(), yours()]),
                )
                .total_at_most(Stat::ManaValue, &Amount::Fixed(8)),
            )
            .effect(&Effect::PutOntoBattlefield(&PutOnto {
                counters: &[(CounterKind::Necrodermis, Amount::Fixed(1))],
                changed: &[Modification::AddTypes(Types::ARTIFACT)],
                ..onto_battlefield(target())
            })),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
