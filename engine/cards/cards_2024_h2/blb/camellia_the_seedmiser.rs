// Generated from the card store by `just card header`: notes go below the end marker.
//! Camellia, the Seedmiser {1}{B}{G}
//! Legendary Creature — Squirrel Warlock, 3/3
//!
//! Menace
//! Other Squirrels you control have menace.
//! Whenever you sacrifice one or more Foods, create a 1/1 green Squirrel creature token.
//! {2}, Forage: Put a +1/+1 counter on each other Squirrel you control. (To forage, exile three
//! cards from your graveyard or sacrifice a Food.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::CamelliaTheSeedmiser
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Squirrel),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(
            &Trigger::sacrifices(Players::You, Subject::A(Filter::Subtype(Subtype::Food)))
                .batched(),
        )
        .effect(&create_tokens(you(), &SQUIRREL, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::FORAGE])).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Squirrel),
                yours(),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);
