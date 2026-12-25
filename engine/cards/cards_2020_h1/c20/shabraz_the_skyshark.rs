// Generated from the card store by `just card header`: notes go below the end marker.
//! Shabraz, the Skyshark {3}{W}{U}
//! Legendary Creature — Shark Bird, 3/3
//!
//! Partner with Brallin, Skyshark Rider
//! Flying
//! Whenever you draw a card, put a +1/+1 counter on Shabraz and you gain 1 life.
//! {W/U}: Target Human gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 66769f892708, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShabrazTheSkyshark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Brallin, Skyshark Rider")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Brallin, Skyshark Rider"),
        )),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::mana(mana("{W/U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Human),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
