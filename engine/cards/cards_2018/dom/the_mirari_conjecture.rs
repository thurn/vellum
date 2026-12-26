// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mirari Conjecture {4}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Return target instant card from your graveyard to your hand.
//! II — Return target sorcery card from your graveyard to your hand.
//! III — Until end of turn, whenever you cast an instant or sorcery spell, copy it. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMirariConjecture
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(3).effect(&grant_trigger(3)),
        Ability::triggered(
            &Trigger::casts(Players::You, instant_or_sorcery()).until(Duration::EndOfTurn),
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
