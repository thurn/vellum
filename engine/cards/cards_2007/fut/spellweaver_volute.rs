// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellweaver Volute {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant instant card in a graveyard
//! Whenever you cast a sorcery spell, copy the enchanted instant card. You may cast the copy
//! without paying its mana cost. If you do, exile the enchanted card and attach this Aura to
//! another instant card in a graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellweaverVolute
    .abilities(&[
        Ability::spell().target(&TargetSpec::graveyard_card(Filter::Types(Types::INSTANT))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Types(Types::SORCERY))).effect(
            &sequence(&[
                may_cast_copy_free(Players::You, Objects::AttachedTo),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        exile(Objects::AttachedTo),
                        choose(
                            Players::You,
                            Objects::All {
                                zone: Zone::Graveyard,
                                filter: Filter::Types(Types::INSTANT),
                            },
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        attach(this(), those()),
                    ]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Codsworth can't move Spellweaver Volute from a graveyard card onto a creature",
    )
    .interaction(&[Card::CodsworthHandyHelper])
    .battlefield(
        P0,
        &[
            Card::CodsworthHandyHelper,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .hand(P0, &[Card::SpellweaverVolute])
    .graveyard(P0, &[Card::Counterspell])
    .actions(&[
        ME.casts(Card::SpellweaverVolute),
        Resolve,
        ME.activates(Card::CodsworthHandyHelper, 2),
        Resolve,
        ME.controls(Card::SpellweaverVolute, 1),
        ME.has(Zone::Graveyard, Card::SpellweaverVolute, 0),
    ])];
}
