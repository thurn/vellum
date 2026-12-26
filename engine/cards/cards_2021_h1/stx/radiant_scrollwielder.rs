// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Scrollwielder {2}{R}{W}
//! Creature — Dwarf Cleric, 2/4
//!
//! Instant and sorcery spells you control have lifelink.
//! At the beginning of your upkeep, exile an instant or sorcery card at random from your graveyard.
//! You may cast it this turn. If a spell cast this way would be put into your graveyard, exile it
//! instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantScrollwielder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                instant_or_sorcery(),
                yours(),
                Filter::InZone(Zone::Stack),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &Players::You,
                instant_or_sorcery(),
            )),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.worded_this_turn().exiled_instead(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCROLLWIELDER: &str = Card::RadiantScrollwielder;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent's spell gains nobody life.
        Scenario::new("Radiant Scrollwielder's controller gains life from their own spells alone")
            .interaction(&[BOLT])
            .battlefield(P0, &[SCROLLWIELDER, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.life(23),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(20),
                THEM.life(17),
            ]),
        Scenario::new("Radiant Scrollwielder exiles a spell card to cast that turn")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[SCROLLWIELDER, Card::Mountain])
            .graveyard(P0, &[BOLT, Card::Island])
            .battlefield(P1, &[Prop::Flier])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Exile, BOLT, 1),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.life(23),
                ME.has(Zone::Exile, BOLT, 1),
                ME.has(Zone::Graveyard, BOLT, 0),
            ]),
    ];
}
