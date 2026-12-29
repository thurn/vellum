// Generated from the card store by `just card header`: notes go below the end marker.
//! Eumidian Wastewaker {2}{B}{B}
//! Creature — Insect Cleric, 4/4
//!
//! Whenever this creature attacks, you and defending player each discard a card or sacrifice a
//! permanent. You draw a card for each land card put into a graveyard this way.
//! Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_CARDS_IN_GRAVEYARD: Objects =
    Objects::Matching(&Objects::Those, Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::EumidianWastewaker
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::DiscardOrSacrifice {
                players: Players::DefendingPlayer,
                with_you: true,
            }),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&LAND_CARDS_IN_GRAVEYARD),
            },
        ])),
        Ability::encore(
            mana("{6}{B}{B}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("draws for land cards discarded or sacrificed by either player")
                .battlefield(P0, &[Card::EumidianWastewaker])
                .hand(P0, &[Card::Swamp])
                .battlefield(P1, &[Card::Plains])
                .library(P0, &[Card::Island; 3])
                .actions(&[
                    ME.passes(),
                    ME.attacks_with(Card::EumidianWastewaker),
                    ME.picks(Card::Swamp),
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
