//! The card store's records for the cards and tokens in a view. The session maps a
//! token's definition to the printing its maker links in the card store.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use vellum_card::{CardDef, Colors, FaceIx, Words};
use vellum_card_records::{NO_IMAGES, unprinted_entry};
pub use vellum_card_records::{TokenMakers, add_printings, token_printing_key};
use vellum_card_store::{Record, STORE};
use vellum_engine::state::Object;
use vellum_engine::{CardTable, GameTable, Layout, Observation};
pub use vellum_protocol::card_records::*;

use crate::protocol::rules_text::effective_type_line;
use vellum_protocol::ipc::FixtureMessage;

#[derive(Clone, Default)]
struct EngineTokens {
    /// The registry order also gives name-only requests their fallback printing.
    makers: Vec<(&'static str, &'static str)>,
    /// Definitions are static and the game table preserves their identity when it creates
    /// or copies a token. Makers that share a definition share its first linked printing.
    keys: HashMap<usize, Box<str>>,
    /// What each token that no printing shows is drawn with, under the key that asks for it.
    unprinted: Vec<(Box<str>, CardEntry)>,
}

impl EngineTokens {
    fn new(cards: &CardTable) -> Self {
        let mut tokens = Self::default();
        for &card in cards.cards().iter().filter(|card| !card.tokens.is_empty()) {
            let maker = card.face_name(FaceIx::FRONT);
            let links = STORE.card(maker).map_or_default(|record| record.tokens);
            // The one printing such a maker links is its token's, renamed (`add_renamed`).
            let renames = card.tokens.len() == 1 && links.len() == 1;
            for (ix, &token) in card.tokens.iter().enumerate() {
                tokens
                    .makers
                    .extend(token.face_ixs().map(|face| (token.face_name(face), maker)));
                if let Some(link) = links.iter().find(|link| link.name == token.name) {
                    tokens
                        .keys
                        .entry(std::ptr::from_ref(token).addr())
                        .or_insert_with(|| {
                            token_printing_key(&link.name, &link.scryfall_id).into_boxed_str()
                        });
                } else if token.face(FaceIx::FRONT).unprinted && !renames {
                    tokens.add_unprinted(token, maker, ix);
                } else if STORE.tokens(token.name).is_empty()
                    && !(tokens.unprinted.iter()).any(|(_, entry)| entry.name == token.name)
                {
                    let key = unprinted_key(token, maker, ix);
                    tokens
                        .unprinted
                        .extend(unprinted(token, maker).map(|entry| (key, entry)));
                }
            }
        }
        tokens.add_renamed(cards);
        tokens
    }

    /// Gives a token that its card file defines itself a key of its own, because printings that
    /// share its name may be other tokens: "Cat Token" names many Cats. A printing that shows
    /// the definition exactly is drawn; otherwise the definition is, over its maker's picture.
    fn add_unprinted(&mut self, token: &'static CardDef, maker: &str, ix: usize) {
        let Some(entry) = unprinted(token, maker) else {
            return;
        };
        let printings = STORE.tokens(token.name);
        let exact = printings
            .iter()
            .find(|p| shows(&p.faces[0], &entry.faces[0]));
        let key = if let Some(printing) = exact {
            token_printing_key(token.name, &printing.scryfall_id).into()
        } else {
            let key = unprinted_key(token, maker, ix);
            self.unprinted.push((key.clone(), entry));
            key
        };
        self.keys
            .entry(std::ptr::from_ref(token).addr())
            .or_insert(key);
    }

    /// A token that the effect renames, such as "a Construct artifact creature token named
    /// Twin", is drawn with the one printing its maker links, unless some maker links a
    /// printing by its name.
    fn add_renamed(&mut self, cards: &CardTable) {
        for &card in cards.cards().iter().filter(|card| card.tokens.len() == 1) {
            let maker = card.face_name(FaceIx::FRONT);
            let links = STORE.card(maker).map_or_default(|record| record.tokens);
            if let [link] = links.as_slice() {
                self.keys
                    .entry(std::ptr::from_ref(card.tokens[0]).addr())
                    .or_insert_with(|| {
                        token_printing_key(&link.name, &link.scryfall_id).into_boxed_str()
                    });
            }
        }
    }

    fn makers(&self) -> TokenMakers<'_> {
        TokenMakers::new(&self.makers).with_unprinted(&self.unprinted)
    }
}

/// The key of the `ix`th token that `maker` makes, which is drawn from its definition.
fn unprinted_key(token: &CardDef, maker: &str, ix: usize) -> Box<str> {
    format!("unprinted:{maker}:{ix}:{}", token.name).into()
}

/// Whether the printed face has the characteristics of the defined one. Reminder text is not
/// one of them (see CR 207.2).
fn shows(printed: &vellum_card_store::Face, defined: &CardFace) -> bool {
    let rules = |text: &Option<String>| {
        let mut depth = 0_u32;
        let kept: String = (text.as_deref().unwrap_or_default().chars())
            .filter(|&c| {
                depth += u32::from(c == '(');
                let kept = depth == 0;
                depth = depth.saturating_sub(u32::from(c == ')'));
                kept
            })
            .collect();
        kept.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    printed.type_line == defined.type_line
        && printed.power == defined.power
        && printed.toughness == defined.toughness
        && printed.colors.len() == defined.colors.len()
        && (defined.colors.iter()).all(|color| printed.colors.contains(color))
        && rules(&printed.oracle_text) == rules(&defined.oracle_text)
}

/// The entry of `token`, which no printing shows, as `maker` makes it: its name, type line, colors,
/// size and rules text are the ones the maker's effect defines (see CR 111.3).
#[allow(
    clippy::disallowed_methods,
    reason = "a token's definition, read before any game"
)]
fn unprinted(token: &'static CardDef, maker: &str) -> Option<CardEntry> {
    let face = token.face(FaceIx::FRONT);
    let rules = vellum_card_text::render_face(token, FaceIx::FRONT);
    let colors = [
        (Colors::WHITE, "W"),
        (Colors::BLUE, "U"),
        (Colors::BLACK, "B"),
        (Colors::RED, "R"),
        (Colors::GREEN, "G"),
    ];
    unprinted_entry(
        maker,
        CardFace {
            name: token.name.to_owned(),
            mana_cost: (face.has_mana_cost).then(|| vellum_card_text::mana_text(face.cost)),
            type_line: format!(
                "Token {}",
                effective_type_line(
                    face.supertypes,
                    face.types,
                    face.subtypes.read(&Words::NONE).iter()
                )
            ),
            oracle_text: (!rules.is_empty()).then_some(rules),
            power: face.power.map(|n| n.to_string()),
            toughness: face.toughness.map(|n| n.to_string()),
            loyalty: None,
            colors: (colors.into_iter())
                .filter(|&(color, _)| face.colors.contains(color))
                .map(|(_, letter)| letter.to_owned())
                .collect(),
            images: NO_IMAGES,
            rooms: Vec::new(),
        },
    )
}

fn engine_tokens(cards: &'static CardTable) -> Cow<'static, EngineTokens> {
    static ENGINE_TOKENS: OnceLock<(&'static CardTable, EngineTokens)> = OnceLock::new();
    let (kept, tokens) = ENGINE_TOKENS.get_or_init(|| (cards, EngineTokens::new(cards)));
    if std::ptr::eq(*kept, cards) {
        Cow::Borrowed(tokens)
    } else {
        Cow::Owned(EngineTokens::new(cards))
    }
}

/// The card-record key of the token or emblem printing linked by its maker.
pub fn token_record_key(cards: &'static CardTable, token: &'static CardDef) -> Option<Box<str>> {
    engine_tokens(cards)
        .keys
        .get(&std::ptr::from_ref(token).addr())
        .cloned()
}

/// A hidden object or face-down token gives the viewer no printing key.
pub fn shown_token_printing<L: Layout>(
    table: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    object: &Object<L>,
) -> Option<Box<str>> {
    if object.is_token() && !object.face().is_face_down() {
        token_record_key(table.cards(), table.def(obs.card(slot)?))
    } else {
        None
    }
}

/// The committed store's records for `request`'s names.
pub fn card_records(request: &CardRecordsRequest, cards: &'static CardTable) -> CardRecords {
    vellum_card_records::card_records(request, engine_tokens(cards).makers())
}

/// The committed store's records for every card or token name among `strings`, whatever else
/// they hold: a recorded fixture's, for every string its views and events show.
pub fn card_records_among<'a>(
    strings: impl IntoIterator<Item = &'a str>,
    cards: &'static CardTable,
) -> CardRecords {
    vellum_card_records::card_records_among(strings, engine_tokens(cards).makers())
}

/// A recorded fixture's [`vellum_protocol::ipc::CARD_RECORDS`] response: the records of every card or
/// token name its views and events show, so its page draws every card with no server.
pub fn fixture_message(messages: &[FixtureMessage], cards: &'static CardTable) -> FixtureMessage {
    vellum_card_records::fixture_message(messages, engine_tokens(cards).makers())
}

/// The same printing the card records endpoint uses for the supplied name.
pub fn record(name: &str, is_token: bool, cards: &'static CardTable) -> Option<Record> {
    vellum_card_records::record(name, is_token, engine_tokens(cards).makers())
}
