//! The card records of a game's decklists.

use std::collections::BTreeSet;

use vellum_session::SeatSupplement;
use vellum_session::card_records::{
    CardRecords, CardRecordsRequest, card_records, token_record_key,
};

/// The Attraction deck each seat brings, as a decklist of card names. An entry of `supplements`
/// names a printing, whose letter changes the numbers lit up and not the card's record.
pub fn attraction_lists(supplements: &[SeatSupplement]) -> Vec<Vec<(u8, String)>> {
    let named = |printing: &str| {
        let (set, number) = printing.split_once(':')?;
        (vellum_cards::CARDS.attractions().iter())
            .find(|card| card.set == set && card.number == number)
            .map(|card| card.name.to_owned())
    };
    (supplements.iter())
        .map(|seat| {
            (seat.lists.attractions.iter())
                .filter_map(|(copies, printing)| Some((*copies, named(printing)?)))
                .collect()
        })
        .filter(|list: &Vec<_>| !list.is_empty())
        .collect()
}

/// The card store's records for every card of `decks`, main decks and sideboards alike, and
/// every token or emblem those cards make.
#[must_use]
pub fn decklist_records(decks: &[Vec<(u8, String)>]) -> CardRecords {
    decklist_records_including(decks, &[])
}

pub(super) fn decklist_records_including(
    decks: &[Vec<(u8, String)>],
    additional_names: &[&str],
) -> CardRecords {
    let mut names: BTreeSet<_> = additional_names
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    let tokens_of = |name: &str, names: &mut BTreeSet<String>| {
        let Some(card) = vellum_cards::CARDS.get(name) else {
            return;
        };
        for &token in card.tokens {
            if let Some(key) = token_record_key(&vellum_cards::CARDS, token) {
                names.insert(key.into_string());
            } else {
                names.extend(
                    token
                        .face_ixs()
                        .map(|face| token.face_name(face).to_owned()),
                );
            }
        }
    };
    for (_, name) in decks.iter().flatten() {
        // An entry with marked colors has the record of the card it marks.
        let name = (vellum_cards::CARDS.get(name)).map_or(name.as_str(), |card| card.name);
        names.insert(name.to_owned());
        tokens_of(name, &mut names);
    }
    // A dungeon is never in a decklist: a card ventures into it from outside the game, and its
    // rooms make tokens (Lost Mine of Phandelver's Goblin) that no deck card lists. Without
    // their records those tokens draw as a card back.
    for &card in vellum_cards::CARDS.cards() {
        let name = card.name;
        let is_dungeon = vellum_card_store::STORE.card(name).is_some_and(|record| {
            (record.faces.first())
                .is_some_and(|face| face.type_line.split_whitespace().next() == Some("Dungeon"))
        });
        if is_dungeon {
            tokens_of(name, &mut names);
        }
    }
    card_records(
        &CardRecordsRequest {
            names: names.into_iter().collect(),
        },
        &vellum_cards::CARDS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game whose decklists hold no dungeon still gets the record of the Goblin that Lost Mine of
    /// Phandelver's Goblin Lair makes, which the player saw drawn as a card back.
    #[test]
    fn decklist_records_include_the_tokens_dungeon_rooms_make() {
        let records = decklist_records(&[vec![(1, "Island".to_owned())]]);
        let goblin = vellum_card_store::STORE
            .card("Lost Mine of Phandelver")
            .and_then(|record| {
                record
                    .tokens
                    .into_iter()
                    .find(|link| link.name == "Goblin Token")
            })
            .expect("the store links the dungeon's Goblin");
        let key =
            vellum_session::card_records::token_printing_key(&goblin.name, &goblin.scryfall_id);
        assert!(records.tokens.contains_key(&key), "no record for {key}");
    }
}
