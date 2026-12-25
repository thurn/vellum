// Generated from the card store by `just card header`: notes go below the end marker.
//! Brallin, Skyshark Rider {3}{R}
//! Legendary Creature — Human Shaman, 3/3
//!
//! Partner with Shabraz, the Skyshark (When this creature enters, target player may put Shabraz
//! into their hand from their library, then shuffle.)
//! Whenever you discard a card, put a +1/+1 counter on Brallin and it deals 1 damage to each
//! opponent.
//! {R}: Target Shark gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 2f42a9571757, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrallinSkysharkRider
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Shabraz, the Skyshark")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Shabraz, the Skyshark"),
        )),
        Ability::triggered(&Trigger::discards(Players::You))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(1),
                },
            ])),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Shark),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
