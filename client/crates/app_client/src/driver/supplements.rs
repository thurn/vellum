//! What a story says the session can take beside a deck (`game_probe::driver::SUPPLEMENTS`).

use std::collections::BTreeMap;
use std::sync::Arc;

use app_screens::screens::start::SupplementCatalog;
use serde::Deserialize;
use serde_json::Value;
use vellum_card::{AttractionCard, Lights};
use vellum_protocol::SupplementLists;

use crate::client::Input;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offered {
    attractions: Vec<Printing>,
    #[serde(default)]
    decks: BTreeMap<String, SupplementLists>,
    #[serde(default)]
    limited: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Printing {
    /// Its set and collector number, such as `unf:200a`.
    id: String,
    name: String,
    lit: Vec<u8>,
}

/// The input that `payload` gives.
///
/// # Panics
///
/// When the payload is not an object of that shape, or a printing has no set or a number that is
/// not from 1 to 6.
pub(super) fn input(payload: &Value) -> Input {
    let offered = Offered::deserialize(payload)
        .unwrap_or_else(|error| panic!("invalid Attractions and stickers: {error}"));
    // The app's own catalog is compiled in, so a card's words are static. A story leaks its few.
    let kept = |text: &str| -> &'static str { String::leak(text.to_owned()) };
    let attractions = (offered.attractions.iter())
        .map(|card| {
            let (set, number) =
                (card.id.split_once(':')).unwrap_or_else(|| panic!("{} names no set", card.id));
            let mask = card.lit.iter().fold(0, |mask, &number| {
                assert!((1..=6).contains(&number), "{number} is on no Attraction");
                mask | 1 << (number - 1)
            });
            AttractionCard {
                name: kept(&card.name),
                set: kept(set),
                number: kept(number),
                lights: Lights::from_mask(mask),
            }
        })
        .collect();
    Input::Supplements(Arc::new(SupplementCatalog {
        attractions,
        decks: offered.decks,
        limited: offered.limited,
    }))
}
