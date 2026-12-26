// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Theft {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card. You may put a card that has an Adventure that player owns from exile into that player's
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_EXILED_CARDS: Objects = Objects::CardsIn {
    players: &target_player(),
    zones: &[Zone::Exile],
};

pub static CARD: CardDef = Printed::MemoryTheft
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            may_choose(
                you(),
                matching(&THEIR_EXILED_CARDS, Filter::HasAdventure),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Graveyard, Place::None),
            ),
            put_into_graveyard(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an empty hand still allows taking the opponent's Adventure")
                .interaction(&[Card::BonecrusherGiant, Card::GiantKiller])
                .hand(P0, &[Card::MemoryTheft])
                .battlefield(P0, &[Card::Swamp; 3])
                .exile(P0, &[Card::GiantKiller])
                .exile(P1, &[Card::BonecrusherGiant])
                .actions(&[
                    ME.casts(Card::MemoryTheft),
                    Resolve,
                    ME.yes(),
                    THEM.has(Zone::Graveyard, Card::BonecrusherGiant, 1),
                    ME.has(Zone::Exile, Card::GiantKiller, 1),
                ]),
        ];
}
