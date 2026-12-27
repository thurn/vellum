// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Deceit {U}{B}
//! Creature — Human Rogue, 1/3
//!
//! Inspired — Whenever this creature becomes untapped, you may discard a nonland card. If you do,
//! search your library for a card with the same mana value as that card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// The mana value is saved while the chosen card is still in hand: one whose own replacement
/// effect shuffles it into a library instead can't be found afterwards.
const SAME_MANA_VALUE: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::Equal,
    StatValue::Amount(&Amount::Carried),
);

pub static CARD: CardDef = Printed::DiscipleOfDeceit
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, nonland()),
                Prompt::new(Purpose::Discard).most(1),
            ),
            with_saved_count(
                &Amount::ManaValue(Objects::Those),
                &sequence(&[
                    discard_cards(those()),
                    if_then(
                        Condition::Did,
                        &search(you(), SAME_MANA_VALUE, Found::RevealToHand),
                    ),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISCIPLE: &str = Card::DiscipleOfDeceit;

    pub const SCENARIOS: &[Scenario] = &[
        // It untaps in its controller's untap step, and the trigger waits for the upkeep.
        Scenario::new("Disciple of Deceit trades a discard for a card of the same mana value")
            .interaction(&[Card::MindStone])
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(DISCIPLE).tapped()])
            .hand(P0, &[Card::Counterspell])
            .library(P0, &[Card::Island, Card::Island, Card::MindStone])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Card::MindStone),
                ME.has(Zone::Graveyard, Card::Counterspell, 1),
                ME.has(Zone::Hand, Card::MindStone, 1),
            ]),
        Scenario::new("Disciple of Deceit may keep the nonland card and search nothing")
            .interaction(&[Card::MindStone])
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(DISCIPLE).tapped()])
            .hand(P0, &[Card::MindStone])
            .library(P0, &[Card::Island, Card::Island, Card::MindStone])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::MindStone, 1),
                ME.has(Zone::Graveyard, Card::MindStone, 0),
            ]),
        // A land card has mana value 0, as Ornithopter does.
        Scenario::new("Disciple of Deceit finds a land for a discarded card of mana value 0")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(DISCIPLE).tapped()])
            .hand(P0, &[Card::Ornithopter])
            .library(P0, &[Card::Plains, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Card::Plains),
                ME.has(Zone::Graveyard, Card::Ornithopter, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        // Darksteel Colossus is shuffled into the library instead, and is still the card
        // discarded, with mana value 11.
        Scenario::new("Disciple of Deceit reads a discarded card that goes to the library")
            .interaction(&[Card::DarksteelColossus])
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(DISCIPLE).tapped()])
            .hand(P0, &[Card::DarksteelColossus])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Card::DarksteelColossus),
                ME.has(Zone::Hand, Card::DarksteelColossus, 1),
            ]),
    ];
}
