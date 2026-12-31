//! Prompt wording by purpose ([`wording`]) and how its templates are filled ([`Holes`]).
//!
//! Each purpose has a title, an optional subtitle and button labels. Its wording can also
//! depend on the decision's part, count or zones.
//!
//! # Arena's words
//!
//! The words are MTG Arena's, exactly, case and punctuation too. The comment above
//! each message gives the moments of the recordings that show it, as `<recording id> <time>`
//! for `just video film` (two recordings where two show it), or says that it is composed.
//! Three things hold throughout:
//!
//! - A browser can show a heading and a line under it. A private look that takes cards into
//!   the hand and bottoms the rest shows "Choose One" or "Choose Two" over the instruction
//!   (`SN9QFe2kM4Y` 54:07.5, 27:05.0). The heading of a sorting tray names the action, as
//!   "Surveil" does over the instructions for dragging (`iRr-GeSF0lI` 1:01:36.5).
//! - A prompt that picks is confirmed by "Submit" and the number picked, a browser that
//!   arranges by "Done", a "may" by "Take Action" or "Decline"; what a cast asks is taken back
//!   by "Cancel" ([`cancel_word`]). An optional discard is a hand pick with "Discard a card?"
//!   above the hand and "Decline" and "Submit 0" as buttons (`3sEoP_s4DQE` 35:54.2).
//! - Arena words many prompts from the text of the card that asks ("Target a creature.",
//!   "Search for a basic land card."). The record carries no such text. Where the decision
//!   names the filter its candidates passed, a look or a search says it (`what`);
//!   otherwise the entry says what Arena says of any card ("Search for a card.") or is
//!   composed from it.
//!
//! A composed string is not in the recordings: it is put together from the nearest one that
//! is, and an entry of `data/ui-conventions.json` whose name begins "Words:" quotes it
//! (`ui_conventions_quotes_every_composed_word` holds the two together).
//!
//! # Messages and holes
//!
//! The words of every purpose are messages in `data/words/en-US/prompts-picks.ftl` (the picks,
//! looks, discards, "may" questions, the target prompts and the shared fragments) and
//! `prompts-purposes.ftl` (the rest), built by [`Holes::said`]; the citation of each is the
//! comment above its message.
//!
//! The holes [`Holes`] carries are the record's and the view's:
//!
//! - `count` and `most`, the record's numbers, and the number's words ("two") that
//!   `prompt-number-word` writes for `most`;
//! - `optional`, whether the decision can end the pick without choosing anything;
//! - `cost`, the record's mana cost as Oracle text writes it;
//! - `source`, the name of the spell or ability that asks;
//! - `what`, one card the filter of the spell or ability that asks describes, with its
//!   article ("an artifact card with mana value 1 or less"), where the decision names one;
//! - `from`, where the card asked about lies when not on the battlefield (" from your
//!   graveyard"), or nothing;
//! - `picked` and `of`, how many are picked and how many the prompt takes: the prompt's state,
//!   which the client adds when it formats.

use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_engine::{Layout, Opt, UnsignedNumber};
use vellum_messages::Msg;

mod chooser;
mod discards;
mod holes;
mod looks;
mod piles;
mod priority;
mod purposes;
mod said;
mod ways;
pub(super) use chooser::zone_tab;
pub use holes::{Does, Holes};
pub(in crate::prompt) use holes::{others, prompt_cost};
pub use piles::{end_words, pile_word};
pub use priority::{PassLeads, pass_words};
#[cfg(test)]
pub use said::Said;
pub use said::{counted, mode_subtitle};
pub(super) use ways::{cast_captions, keyword_caption, mana_label, omen_words, payment_caption};

/// Tiered's heading and instruction (`9NBkUDWlVXc 32:15.7`, `SKdweFR8E9s 1:13:03.3`).
pub(super) fn tiered_words() -> (Msg, Msg) {
    (Msg::prompt_tiered_title(), Msg::prompt_tiered_subtitle())
}

/// The heading and instruction when several modes can be toggled (`E5Hzcz9AWLk` 25:44.5).
/// With only one legal option the ordinary Choose One heading applies (`krskVfn2v5Q` 16:53.0).
/// `up_to` is the most modes an ability that chooses "up to" a number may take, which its
/// heading says, because the number can come from the game and not from the card.
pub(super) fn range_words(up_to: Option<u16>) -> (Msg, Msg) {
    let title = up_to.map_or_else(Msg::prompt_modes_range, |most| {
        Msg::prompt_modes_up_to(i64::from(most))
    });
    (title, Msg::prompt_modes_single())
}

/// The heading and instruction of modes chosen within a budget of pawprints
/// (`sPb-ekv9d1c 1:12:39`, `yL8aHeztXdY 47:20`).
pub(super) fn budget_words() -> (Msg, Msg) {
    (
        Msg::prompt_modes_budget(),
        Msg::prompt_modes_budget_repeat(),
    )
}

/// Spree's heading and instruction (`iRr-GeSF0lI 24:13.0, 36:28.5`).
pub(super) fn spree_words() -> (Msg, Msg) {
    (Msg::prompt_spree_title(), Msg::prompt_spree_subtitle())
}

/// The title of a mode's target prompt: "Target a creature. (1 of 2)". `subject` is what the
/// mode targets, as the card's rules text says it, or none where the mode names none; the
/// count of which target it is follows where the spell asks more than one.
pub fn modal_target_title(subject: Option<&str>, pick: usize, total: u8) -> Msg {
    let pick = i64::try_from(pick).unwrap_or(i64::MAX);
    let total = i64::from(total);
    match (subject, total > 1) {
        (Some(what), false) => Msg::prompt_modal_target_title(what),
        (None, false) => Msg::prompt_modal_target_any(),
        (Some(what), true) => Msg::prompt_modal_target_numbered(what, pick, total),
        (None, true) => Msg::prompt_modal_target_any_numbered(pick, total),
    }
}

/// The button that takes a prompt back: "Cancel" under what a cast asks and under a browser of
/// ways to use a card, "Cancel Attacks" and "Cancel Blocks" once a creature is declared.
pub fn cancel_word(purpose: Purpose) -> Msg {
    match purpose {
        Purpose::Attack => Msg::prompt_cancel_attacks(),
        Purpose::Block => Msg::prompt_cancel_blocks(),
        _ => Msg::prompt_cancel(),
    }
}

/// The label of one of learn's actions, a [`Purpose::Learn`] option: "Lesson", "Discard, draw"
/// or "Nothing" (composed, `prompt-learn`).
pub fn learn_option(option: u8) -> Msg {
    match option {
        Purpose::LEARN_LESSON => Msg::prompt_learn_lesson(),
        Purpose::LEARN_REDRAW => Msg::prompt_learn_redraw(),
        _ => Msg::prompt_learn_nothing(),
    }
}

/// The label of an option that names a kind of counter by its place in [`CounterKind::ALL`]: the
/// kind to remove ([`Purpose::RemoveCounterKind`], "+1/+1 counter") or the kind to put
/// ([`Purpose::AddCounterKind`], "Flying"). `None` for any other option.
pub(crate) fn counter_kind_option<L: Layout>(purpose: Purpose, option: Opt<L>) -> Option<Msg> {
    let (Purpose::RemoveCounterKind | Purpose::AddCounterKind, Opt::Number(n)) = (purpose, option)
    else {
        return None;
    };
    let kind = CounterKind::ALL.get(usize::from(UnsignedNumber::to_u8_saturating(n)))?;
    let name = kind.name();
    if purpose == Purpose::RemoveCounterKind {
        return Some(Msg::prompt_remove_counter_kind_option(name));
    }
    let mut letters = name.chars();
    let first = letters.next().map(char::to_uppercase).into_iter().flatten();
    let capitalized: String = first.chain(letters).collect();
    Some(Msg::prompt_add_counter_kind_option(capitalized))
}

/// The label of one choice of where to search, a [`Purpose::SearchZone`] option.
pub fn search_zone_option(option: u8) -> Msg {
    match option {
        Purpose::SEARCH_LIBRARY => Msg::prompt_search_zone_library(),
        Purpose::SEARCH_GRAVEYARD => Msg::prompt_search_zone_graveyard(),
        Purpose::SEARCH_HAND_GRAVEYARD => Msg::prompt_search_zone_hand_graveyard(),
        Purpose::SEARCH_ALL => Msg::prompt_search_zone_all(),
        Purpose::SEARCH_HAND => Msg::prompt_search_zone_hand(),
        Purpose::SEARCH_HAND_LIBRARY => Msg::prompt_search_zone_hand_library(),
        _ => Msg::prompt_search_zone_both(),
    }
}

/// The counters a question asks a player to pay: one energy symbol for each counter up to four,
/// as Arena's "Pay {E}{E}?" (`Tg8DchnuSjE` 22:57.0), and the number before one symbol for none or
/// for more than four, "6 {E}". A cost printed on a card repeats the symbol however many it is
/// (`counter_payment`).
pub(crate) fn counters_asked(kind: CounterKind, count: u8) -> String {
    match (kind, count) {
        (CounterKind::Energy, 0 | 5..) => {
            format!("{count} {}", vellum_card_text::counter_payment(kind, 1))
        }
        _ => vellum_card_text::counter_payment(kind, count),
    }
}

/// What the yes and then the no of a question whose answers are a chooser's options do, each as
/// the sentence on its face: for fabricate and endure, put `most` +1/+1 counters on the permanent
/// called `name` or create the tokens, for riot, put the counter on it or give it haste, and for a counter of the kind `most` indexes, put one or
/// remove one. None for any other purpose.
pub(super) fn counters_or_tokens(purpose: Purpose, most: u16, name: &str) -> Option<[Msg; 2]> {
    let most = i64::from(most);
    match purpose {
        Purpose::Fabricate => Some([
            Msg::prompt_fabricate_counters(most, name),
            Msg::prompt_fabricate_tokens(most),
        ]),
        Purpose::Endure => Some([
            Msg::prompt_endure_counters(most, name),
            Msg::prompt_endure_token(most),
        ]),
        Purpose::Riot => Some([Msg::prompt_riot_counter(name), Msg::prompt_riot_haste(name)]),
        Purpose::PutOrRemoveCounter => {
            let kind = purposes::counter_name(u16::try_from(most).unwrap_or(u16::MAX));
            Some([
                Msg::prompt_put_or_remove_counter_put(kind),
                Msg::prompt_put_or_remove_counter_remove(kind),
            ])
        }
        _ => None,
    }
}

/// What a pile is called, a [`Purpose::ChoosePile`] option: "Pile 1", the face-down pile if one is, or
/// "Pile 2".
pub fn pile_option(option: u8) -> Msg {
    if option == 0 {
        Msg::prompt_choose_pile_first()
    } else {
        Msg::prompt_choose_pile_second()
    }
}

/// The two sides of a mana value guess ([`Purpose::GuessManaValue`]): "Greater than {over}" for
/// option 0 and "{over} or less" for option 1.
pub fn guess_mana_value_option(over: u16, option: u8) -> Msg {
    let over = i64::from(over);
    if option == 0 {
        Msg::prompt_guess_mana_value_over(over)
    } else {
        Msg::prompt_guess_mana_value_at_most(over)
    }
}

/// What an option of [`Purpose::ChooseSticker`] offers a player whose sheets are `sheets`: the words
/// of a name, a picture's place on its sheet, rules text, or a power and toughness, with what it costs, or
/// "Done" to put no sticker on the object. `None` for a sticker of no sheet of theirs.
pub(crate) fn sticker_option(
    option: u8,
    mut sheets: impl Iterator<Item = (u8, vellum_card::SheetId)>,
) -> Option<Msg> {
    use vellum_card::StickerFace;
    let Some(id) = Purpose::sticker_of_option(option) else {
        return Some(Msg::prompt_done());
    };
    let (_, sheet) = sheets.find(|&(place, _)| place == id.sheet)?;
    let sticker = sheet.sticker(id.slot);
    let tickets = i64::from(sticker.tickets);
    Some(match sticker.face {
        StickerFace::Name(words) => Msg::prompt_sticker_option_name(words),
        StickerFace::Art(place) => Msg::prompt_sticker_option_art(i64::from(place) + 1),
        StickerFace::Ability(_) => {
            Msg::prompt_sticker_option_ability(sheet.ability_text(id.slot)?, tickets)
        }
        StickerFace::PowerToughness(power, toughness) => {
            Msg::prompt_sticker_option_size(format!("{power}/{toughness}"), tickets)
        }
    })
}

/// The button that ends a choice of [`Purpose::RerollDice`]: it pays once a die is taken, and before
/// that it declines.
pub(crate) fn reroll_end(prompt: vellum_engine::card::Prompt) -> Msg {
    if prompt.count == 0 {
        Msg::prompt_decline()
    } else {
        Msg::prompt_pay_cost_yes(crate::protocol::mana_text(prompt.cost))
    }
}

/// The name of the sector at `option`'s place in [`vellum_card::Sector::ALL`].
pub fn sector_option(option: u8) -> Option<Msg> {
    use vellum_card::Sector;
    Some(match Sector::from_index(option)? {
        Sector::Alpha => Msg::prompt_sector_alpha(),
        Sector::Beta => Msg::prompt_sector_beta(),
        Sector::Gamma => Msg::prompt_sector_gamma(),
    })
}

/// The level printed on each option of the Class chooser.
pub(super) fn class_level(level: u8) -> Msg {
    Msg::prompt_class_level(i64::from(level))
}

#[cfg(test)]
mod tests;

/// The permanent types accepted in one keep choice, with their articles.
fn keep_by_type(category: u16) -> Msg {
    use vellum_engine::card::Types;

    let names: [(Types, fn() -> Msg); 7] = [
        (Types::ARTIFACT, Msg::prompt_keep_by_type_artifact),
        (Types::BATTLE, Msg::prompt_keep_by_type_battle),
        (Types::CREATURE, Msg::prompt_keep_by_type_creature),
        (Types::ENCHANTMENT, Msg::prompt_keep_by_type_enchantment),
        (Types::KINDRED, Msg::prompt_keep_by_type_kindred),
        (Types::LAND, Msg::prompt_keep_by_type_land),
        (Types::PLANESWALKER, Msg::prompt_keep_by_type_planeswalker),
    ];
    let mut types = names
        .into_iter()
        .filter(|&(kind, _)| Types(category).contains(kind))
        .map(|(_, name)| name());
    let what = types
        .next()
        .map_or_else(Msg::prompt_keep_by_type_permanent, |first| {
            types.fold(first, Msg::prompt_keep_by_type_or)
        });
    Msg::prompt_keep_by_type_title(what)
}
