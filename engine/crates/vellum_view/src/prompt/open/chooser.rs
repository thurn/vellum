//! The prompts of the card chooser: a spell's modes, and choices of instructions, rooms,
//! counters and other alternatives.

use vellum_card::{Effect, KeywordEffect, Modal, Objects};
use vellum_engine::{
    SlotId as _, Zone,
    state::{StackEntry, StackItem},
};

use super::super::rolled_dice;
use super::{
    Choice, Decision, GameTable, Holes, Layout, ModeIx, ModeOption, ModePicks, ModeSelection, Msg,
    ObjectId, Observation, Opt, PromptView, Purpose, ShapeBody, budget_words, counters_or_tokens,
    mana_text, mode_subtitle, offers_pass, range_words, spree_words, tiered_words,
    token_record_key,
};

// An attachment created by every mode goes on the triggering permanent. Its border shows
// where the token will go without turning it into a target or another decision.
fn attachment_host<L: Layout>(
    entry: &StackEntry<L>,
    modal: &Modal,
    obs: Observation<'_, L>,
) -> Option<ObjectId> {
    let StackItem::Triggered { info, .. } = entry.item else {
        return None;
    };
    let host = info.object?;
    let creates_on_host = |mode: &vellum_card::Mode| {
        matches!(
            mode.effect,
            Effect::Keyword(KeywordEffect::CreateAttached {
                to: Objects::TriggeredOn,
                ..
            })
        )
    };
    (obs.shown().is_current(host)
        && obs.object(host.slot).zone() == Zone::Battlefield
        && modal.modes.iter().all(creates_on_host))
    .then(|| ObjectId(host.slot.num()))
}

/// Unavailable modes keep their rules text, but have no decision index to answer with.
pub(super) fn show_modes<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    holes: &Holes<'_>,
) {
    use crate::protocol::rules_text::{choosing_modes, mode_label};
    let Some((entry, modal, picks)) = choosing_modes(t, obs) else {
        return;
    };
    if let Some(slot) = attachment_host(entry, modal, obs) {
        view.marks.push(crate::prompt::Marked {
            on: crate::script::Subject::Object { slot },
            mark: crate::script::Mark::Selected,
        });
    }
    let mut candidates = [None; ModePicks::MAX_MODES];
    for i in 0..d.len() {
        let index = u16::try_from(i).expect("a spell has at most eight modes");
        if let Some(Opt::Number(mode)) = d.candidates.option(Choice(index)) {
            candidates[vellum_engine::UnsignedNumber::to_usize(mode)] = Some(index);
        }
    }
    let indices = (0u8..).zip(modal.modes).map(|(index, _)| index);
    // A spree spell's chooser shows its own cost beside the modes', for the running total.
    let spree = modal
        .spree
        .then(|| {
            let (entry, ..) = choosing_modes(t, obs)?;
            let slot = entry.spell()?.slot;
            let card = obs.card(slot)?;
            Some(mana_text(t.def(card).face(obs.object(slot).face()).cost))
        })
        .flatten();
    // With one legal mode, the player picks it directly (krskVfn2v5Q 16:53.0).
    let budget = (modal.choose.budget != 0).then_some(modal.choose.budget);
    // A repeating "up to" picks one mode at a time, as other repeated modes do.
    let up_to_repeats =
        modal.repeat && modal.choose.min == 0 && !modal.choose.x && budget.is_none();
    let range = !modal.spree
        && modal.extra.is_none()
        && modal.choose.is_range()
        && budget.is_none()
        && !modal.repeat;
    let single = range && picks.is_empty() && d.len() == 1;
    if modal.tiered {
        (view.title, view.subtitle) = tiered_words();
    } else if modal.spree {
        (view.title, view.subtitle) = spree_words();
    } else if budget.is_some() {
        (view.title, view.subtitle) = budget_words();
    } else if single {
        view.count = Some(1);
        view.words.confirm = Msg::default();
        view.title = Msg::prompt_modes_title(1);
        view.subtitle = Msg::prompt_modes_single();
    } else if up_to_repeats {
        view.title = range_words(Some(modal.choose.max.into())).0;
        view.subtitle = mode_subtitle(true, true, d.prompt.most);
    } else if range {
        (view.title, view.subtitle) = range_words(modal.choose.up_to.map(|_| holes.count));
    } else if modal.any_number_if_kicked() && d.prompt.count > 1 {
        // Kicked, it takes any number: "up to" all of them, as other such choices say.
        (view.title, view.subtitle) = range_words(Some(d.prompt.count));
    } else {
        view.subtitle = mode_subtitle(holes.count > 1, modal.repeat, holes.most);
    }
    if modal.extra.is_some_and(|extra| extra.optional) {
        // The engine offers Pass once the required modes have been chosen.
        view.words.confirm = Msg::default();
    }
    view.body = ShapeBody::Mode {
        about: view.about.clone(),
        piles: Vec::new(),
        selection: Some(ModeSelection {
            remaining: if single {
                1
            } else {
                u8::try_from(d.prompt.most).unwrap_or(u8::MAX)
            },
            repeat: modal.repeat,
            picked: indices
                .clone()
                .map(|index| picks.count(ModeIx::new(index)))
                .collect(),
            options: indices
                .zip(modal.modes)
                .map(|(index, mode)| ModeOption {
                    label: Msg::literal(
                        mode_label(t, obs, index).expect("each printed mode has text"),
                    ),
                    candidate: candidates[usize::from(index)],
                    additional_cost: (modal.tiered || !mode.cost.is_empty())
                        .then(|| mana_text(mode.cost)),
                    name: mode.label.map(str::to_owned),
                    pawprints: (mode.pawprints != 0).then_some(mode.pawprints),
                    token_printing: None,
                    face_down: false,
                    player: None,
                    sticker: None,
                })
                .collect(),
            spree,
            shared: crate::protocol::rules_text::escalate_line(t, obs),
            range: range && !single,
            // A spell that may choose any number may submit none once it was kicked.
            optional: (modal.choose.up_to.is_some() && !modal.any_number_if_kicked())
                || budget.is_some()
                || (modal.any_number_if_kicked() && picks.is_empty() && offers_pass(d)),
            budget,
        }),
        displays: Vec::new(),
    };
}

/// The chooser's entry for an option the decision has words for.
fn labelled_option<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    (index, option): (u16, Opt<L>),
    label: Msg,
) -> ModeOption {
    let (token_printing, face_down) = crate::protocol::returned_face(t, obs, d, option);
    ModeOption {
        label,
        candidate: Some(index),
        additional_cost: None,
        name: None,
        pawprints: None,
        token_printing,
        face_down,
        player: crate::protocol::direction_player(t, obs, option),
        sticker: None,
    }
}

/// A choice of instructions, rooms, costs or other alternatives uses the modal chooser.
pub(super) fn show_choices<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    use crate::prompt::wording;
    use crate::protocol::rules_text::{dungeon_path_rooms, room_label};
    let purpose = d.prompt.purpose;
    if purpose == Purpose::OneOf {
        view.about.extend(crate::protocol::choice_source(t, obs));
        if let Some(subtitle) = assigned_dice_subtitle(t, obs) {
            view.subtitle = subtitle;
        }
    }
    if (matches!(purpose, Purpose::OneOf | Purpose::Vote) || rolled_dice::may_change(purpose))
        && d.candidates.options().any(|o| o == Opt::Done)
    {
        view.words.confirm = Msg::prompt_decline();
    }
    if purpose == Purpose::RerollDice {
        view.words.confirm = wording::reroll_end(d.prompt);
    }
    let options: Vec<ModeOption> = (0..d.len())
        .filter_map(|i| {
            let index = u16::try_from(i).ok()?;
            let option = d.candidates.option(Choice(index))?;
            if let Some(label) = crate::protocol::choice_label(t, obs, d, option) {
                return Some(labelled_option(t, obs, d, (index, option), label));
            }
            let Opt::Number(room) = option else {
                return None;
            };
            let number = vellum_engine::UnsignedNumber::to_u8_saturating(room);
            let offers_card = matches!(purpose, Purpose::CreateTokenKind | Purpose::CardToCopy);
            let token = (offers_card.then(|| t.offered_token(d.prompt, number))).flatten();
            // A dungeon is named with how many rooms its venture marker passes through to
            // complete it, the length of each path from its topmost room to its bottommost.
            let label = if let Some(token) = token {
                crate::protocol::card_label(Some(token.name))
            } else if purpose == Purpose::Learn {
                wording::learn_option(number)
            } else if purpose == Purpose::SearchZone {
                wording::search_zone_option(number)
            } else if purpose == Purpose::Sector {
                wording::sector_option(number)?
            } else if purpose == Purpose::GuessManaValue {
                wording::guess_mana_value_option(d.prompt.count, number)
            } else if let Purpose::RemoveCounterKind | Purpose::AddCounterKind = purpose {
                wording::counter_kind_option::<L>(purpose, Opt::Number(room))?
            } else if purpose == Purpose::ChooseKeyword {
                Msg::prompt_choose_keyword_option(crate::protocol::choose_keyword_label(
                    t, obs, number,
                ))
            } else if purpose == Purpose::CostChoice {
                Msg::prompt_cost_choice_option(crate::protocol::cost_choice_label(t, obs, number)?)
            } else if purpose == Purpose::Form {
                Msg::prompt_form_option(crate::protocol::form_label(t, obs, d, number)?)
            } else if purpose == Purpose::Dungeon {
                let def = t.dungeon::<L::Card>(number)?.1;
                match dungeon_path_rooms(def) {
                    (fewest, most) if fewest == most => {
                        Msg::prompt_dungeon_option(def.name, i64::from(most))
                    }
                    (fewest, most) => Msg::prompt_dungeon_option_range(
                        def.name,
                        i64::from(fewest),
                        i64::from(most),
                    ),
                }
            } else {
                // The card's own text: an anchor word's abilities, a chapter's, or a room's.
                Msg::literal(if purpose == Purpose::Anchor {
                    let (def, face, word) = t.anchor(number)?.printed_at();
                    vellum_card_text::render_anchor(def, face, word)
                } else if purpose == Purpose::ReadAhead {
                    crate::protocol::chapter_label(t, obs, d, number)?
                } else {
                    room_label(t, obs, d.player, number)?
                })
            };
            Some(ModeOption {
                label,
                candidate: Some(index),
                additional_cost: None,
                name: None,
                pawprints: None,
                // A card to copy has a record of its own, under its name.
                token_printing: token.and_then(|token| {
                    if purpose == Purpose::CardToCopy {
                        Some(token.name.into())
                    } else {
                        token_record_key(t.cards(), token)
                    }
                }),
                face_down: false,
                player: None,
                sticker: None,
            })
        })
        .collect();
    if options.is_empty() {
        return;
    }
    view.body = choose_one_of(view.about.clone(), options);
}

/// The instruction that uses the chosen value, as the resolving card describes it.
fn assigned_dice_subtitle<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Option<Msg> {
    let entry = obs.resolving_entry()?;
    let ability = entry.ability_in(t)?;
    let assignment = ability.dice_assignment()?;
    let instruction = vellum_card_text::render_instruction(
        t.def(entry.card()),
        entry.face(),
        ability,
        &assignment,
        &obs.shown().entry_words(entry),
    );
    Some(Msg::prompt_dice_assignment(instruction))
}

/// The two answers of a fabricate or endure question, in the chooser a modal ability's modes use
/// (`HZqIS7wFshc` 9:03.5, `nvFECVD1Sfg` 21:05.5). The rules ask a yes or no: the yes puts the
/// counters on the permanent the question is about and the no creates the tokens.
pub(super) fn show_counters_or_tokens<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let name = (d.about.min(|slot| slot)).and_then(|slot| crate::protocol::name(t, obs, slot));
    let Some([counters, tokens]) =
        name.and_then(|name| counters_or_tokens(d.prompt.purpose, d.prompt.most, name))
    else {
        return;
    };
    let options = (0..d.len())
        .filter_map(|i| {
            let index = u16::try_from(i).ok()?;
            let label = match d.candidates.option(Choice(index))? {
                Opt::Yes => &counters,
                Opt::No => &tokens,
                _ => return None,
            };
            Some(ModeOption {
                label: label.clone(),
                candidate: Some(index),
                additional_cost: None,
                name: None,
                pawprints: None,
                token_printing: None,
                face_down: false,
                player: None,
                sticker: None,
            })
        })
        .collect();
    view.body = choose_one_of(view.about.clone(), options);
}

/// The chooser in which one press on one of `options`, about the objects `about`, answers.
fn choose_one_of(about: Vec<ObjectId>, options: Vec<ModeOption>) -> ShapeBody {
    ShapeBody::Mode {
        about,
        piles: Vec::new(),
        selection: Some(ModeSelection {
            remaining: 1,
            repeat: false,
            picked: vec![0; options.len()],
            options,
            spree: None,
            shared: None,
            range: false,
            optional: false,
            budget: None,
        }),
        displays: Vec::new(),
    }
}
