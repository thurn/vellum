// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Illuminator {1}{U}{U}
//! Creature — Spirit, 2/3
//!
//! Flying
//! Whenever this creature enters or attacks, exile a card from a graveyard.
//! You may look at the top card of your library any time.
//! Once each turn, you may cast a spell from the top of your library if it shares a card type with
//! a card exiled with this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exile a card from a graveyard."
static EXILE_A_CARD: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_linked(those()),
]);

pub static CARD: CardDef = Printed::CemeteryIlluminator
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&EXILE_A_CARD),
        whenever_attacks(&EXILE_A_CARD).in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopOnceEachTurn {
                spells: Filter::SharesCardTypeWith(&Objects::ExiledWithThis),
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cemetery Illuminator casts the exiled card's type from the library")
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Plains],
                )
                .hand(P0, &[Card::CemeteryIlluminator])
                .graveyard(P1, &[Prop::UntargetedSpell])
                .library(P0, &[Prop::Sorcery, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::CemeteryIlluminator),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Exile, Prop::UntargetedSpell, 1),
                    ME.casts(Prop::Sorcery),
                    Resolve,
                    // The sorcery gives 3 life to the controller of the creature it targets.
                    ME.life(23),
                ]),
        ];
}
