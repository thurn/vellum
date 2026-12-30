// Generated from the card store by `just card header`: notes go below the end marker.
//! Pako, Arcane Retriever {3}{R}{G}
//! Legendary Creature — Elemental Dog, 3/3
//!
//! Partner with Haldan, Avid Arcanist
//! Haste
//! Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on
//! each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = those();
static NONCREATURES: Objects = matching(&EXILED, Filter::Not(&Filter::Types(Types::CREATURE)));

pub static CARD: CardDef = Printed::PakoArcaneRetriever
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Haldan, Avid Arcanist")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Haldan, Avid Arcanist"),
        )),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            add_counters(those(), CounterKind::Fetch, 1),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&NONCREATURES),
            },
        ])),
    ])
    .card();
