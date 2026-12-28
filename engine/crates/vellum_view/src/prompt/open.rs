//! A decision's prompt as its seat is sent it ([`PromptView`]): the record the decision
//! carries ([`Prompt`]) by public slot and relative to the viewer, worded by the table.

use vellum_engine::card::{
    ManaCost, Measure, ModeIx, ModePicks, Part, Place, Prompt, Purpose, Types,
};
use vellum_engine::filter::Evaluate as _;
use vellum_engine::memos::LinkKind;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Seat, State, Zone,
};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeOption, ModeSelection};

use super::pick::materials;
use super::wording::{
    Does, Holes, budget_words, cancel_word, counters_asked, counters_or_tokens, end_words,
    modal_target_title, mode_subtitle, pile_word, range_words, spree_words, tiered_words,
};
use super::{Lies, Pile, PromptView, ShapeBody, Words};
use crate::card_records::token_record_key;
use crate::protocol::ObjectId;
use crate::protocol::{Side, ZoneName, division_targets, mana_text, shown, side, slots};
use crate::script::Subject;

/// The body of a division: what there is to give out, and each recipient's share as the
/// prompt opens, which is the least it may be given.
fn show_division<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    let (targets, total, least) = if let Some(targets) = division_targets(obs) {
        view.about = targets
            .iter()
            .filter_map(|target| match *target {
                Subject::Object { slot } => Some(slot),
                _ => None,
            })
            .collect();
        (targets, u64::from(d.prompt.count), 1)
    } else {
        // Divided as the instruction is followed, among untargeted objects: those still to be
        // given a share are what the decision is about, and `most` is what is left.
        let targets = view
            .about
            .iter()
            .map(|&slot| Subject::Object { slot })
            .collect::<Vec<_>>();
        let Some(Opt::Number(least)) = d.candidates.option(Choice::at(0)) else {
            unreachable!("a share is answered with a number, the least first")
        };
        let least = vellum_engine::UnsignedNumber::to_u64(least);
        (targets, u64::from(d.prompt.most), least)
    };
    let used = least * u64::try_from(targets.len()).expect("target count fits u64");
    view.body = ShapeBody::Divide {
        total,
        left: total - used,
        shares: targets
            .into_iter()
            .map(|on| super::Share { on, amount: least })
            .collect(),
    };
}

/// The prompt the pick `d` asks belongs to, as the seat `obs` sees for is sent it; `asker`
/// names the spell or ability whose resolution asks, and `what` says one card its filter
/// describes where the decision names that filter ([`Decision::filter`]).
///
/// It says the record and its words. The prompt's state (its marks, its buttons and what is
/// picked) is not the session's yet ([`ShapeBody::Candidates`]): [`Held`](super::Held) adds
/// it where the session holds the shape's state.
#[allow(
    clippy::too_many_lines,
    reason = "one field after another of the prompt"
)]
pub fn prompt_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    asker: Option<&str>,
    what: Option<&str>,
    does: Does,
) -> PromptView {
    // The card the question is about, and the first of the cards the prompt shows.
    let about = d.about.min(|slot| slot);
    let materials = materials::picks(obs.shown(), t, d);
    let shown_slot = if materials {
        materials::first(obs, d)
    } else {
        shown(obs, d)
    };
    let shown = shown_slot.map(|slot| obs.object(slot));
    // A choice of how many counters to pay names one counter of the kind: "{E}".
    let counters = match d.prompt.purpose {
        Purpose::PayAnyCounters => d.prompt.counter_kind().map(|kind| (kind, 1)),
        _ => d.prompt.counter_cost(),
    };
    let cost = counters
        .map(|(kind, count)| counters_asked(kind, count))
        .or_else(|| (d.prompt.cost != ManaCost::default()).then(|| mana_text(d.prompt.cost)));
    let holes = Holes {
        count: d.prompt.count,
        most: d.prompt.most,
        // A choice of up to a number of objects, or of no target or one ("up to one target").
        optional: d.kind == DecisionKind::ChooseUpTo
            || (d.kind == DecisionKind::TargetCount && d.prompt.most == 1),
        cost: cost.as_deref(),
        source: asker,
        what,
        from: about.map(|slot| obs.object(slot).zone()),
        others: super::wording::others(obs, d, about, shown_slot),
        does,
    };
    // A look that may take nothing is its sentence as a question, whether the run opens by
    // asking (`Part::Whether`) or ends with none picked, as Arena's "Put an artifact,
    // creature, enchantment, or land card onto the battlefield?" over Decline and Submit 0
    // (`sybcO8S7x6A 26:33.5`, `nBj2ikeYCtk 17:02.5`).
    let takes_none = d.prompt.purpose == Purpose::Look
        && (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(Opt::Done));
    let worded_as = if takes_none {
        d.prompt.part(Part::Whether)
    } else {
        d.prompt
    };
    let zone = shown.as_ref().map(vellum_engine::state::Object::zone);
    let mut words = worded(&d.prompt, zone, &holes);
    if takes_none {
        words.title = holes.said(&worded_as, zone).title;
    }
    if let Some(need) =
        evidence_needed(d.prompt, obs.shown(), t, obs.resolving_ability(t).is_some())
    {
        words.title = Msg::prompt_collect_evidence_title();
        words.subtitle = Msg::prompt_collect_evidence_subtitle(i64::from(need));
    }
    // A cost of a total mana value takes any number of permanents, which its words name.
    if d.prompt.purpose == Purpose::ExileCost
        && let Some(what) = what
        && vellum_engine::exact_total_being_paid(obs.shown(), t).is_some()
    {
        words.title = Msg::prompt_exile_cost_title(what);
    }
    let mut view = PromptView {
        about: slots(crate::protocol::slots_by_id(d.about)),
        from: shown_slot.zip(shown.as_ref()).map(|(slot, card)| Lies {
            // A card in a shared library or graveyard has no owner: the pile is named for the
            // player who decides.
            player: side(
                obs,
                if obs.shown().in_shared_zone(slot) {
                    d.decider
                } else {
                    card.owner().unwrap_or(d.decider)
                },
            ),
            zone: card.zone().into(),
        }),
        ..words
    };
    let any_number = materials::any_number_of_cards(obs.shown(), t, d);
    if materials || any_number.is_some() {
        materials::word(&mut view, obs, d, any_number.as_deref().or(what));
    }
    if let vellum_engine::Candidates::NumberRange(max) = d.candidates {
        view.body = ShapeBody::Number {
            values: Vec::new(),
            range_max: Some(vellum_engine::UnsignedNumber::to_u64(max)),
            value: 0,
            detail: None,
            symbols: Vec::new(),
        };
    }
    word_revealed_pick(&mut view, &holes, worded_as, obs, d.player);
    word_hand_pick(&mut view, &holes);
    word_selection(&mut view, t, obs, d, &holes);
    show_answers(&mut view, t, obs, d, &holes);
    if d.prompt.purpose == Purpose::Target
        && d.prompt.part == Part::Pick
        && let Some((spec, words, pick, total)) = crate::protocol::rules_text::modal_target(t, obs)
    {
        let subject = vellum_card_text::render_target_subject(
            *spec,
            &words,
            crate::protocol::asker::targeting_face(t, obs),
        );
        view.title = modal_target_title(subject.as_deref(), pick, total);
    }
    view
}

/// The body of a prompt whose answers the view lists itself: the options of a chooser, two piles,
/// a spell's modes, or the shares of a division.
fn show_answers<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    holes: &Holes<'_>,
) {
    match d.prompt.purpose {
        // Arena asks it as a line over the table with a button for each cost
        // (`g_Oit-lEcs4` 12:05.5), not in the chooser of an ability's costs.
        Purpose::CostChoice if crate::protocol::asks_additional_cost(obs, d) => {
            view.title = Msg::prompt_additional_cost_title();
            view.subtitle = Msg::default();
        }
        Purpose::Room
        | Purpose::Dungeon
        | Purpose::Learn
        | Purpose::SearchZone
        | Purpose::Door
        | Purpose::OneOf
        | Purpose::CostChoice
        | Purpose::Form
        | Purpose::RemoveCounterKind
        | Purpose::AddCounterKind
        | Purpose::CreateTokenKind
        | Purpose::CardToCopy
        | Purpose::ChooseKeyword
        | Purpose::Anchor
        | Purpose::ReadAhead
        | Purpose::GuessManaValue
        | Purpose::Vote
        | Purpose::Sector => show_choices(view, t, obs, d),
        Purpose::ChoosePile | Purpose::ChooseRevealedPile | Purpose::ExiledPiles => {
            show_piles(view, t, obs, d);
        }
        Purpose::Modes => show_modes(view, t, obs, d, holes),
        Purpose::DivideDamage | Purpose::DistributeCounters => show_division(view, obs, d),
        _ => {}
    }
}

/// Say what limits the picks, what happens to the permanent on a decline, or what each answer
/// does.
fn word_selection<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    holes: &Holes<'_>,
) {
    match d.prompt.purpose {
        purpose if purpose.answers_are_modes() => show_counters_or_tokens(view, t, obs, d),
        Purpose::May
            if d.prompt.places[1] == Place::Graveyard
                && let (Some(slot), Some(source)) = (d.about.sole(), holes.source)
                && let Some(target) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_accept_damage(source, i64::from(d.prompt.count));
            view.subtitle = Msg::prompt_destroy_otherwise(target.name(t));
        }
        Purpose::May
            if d.prompt.places == [Place::Battlefield, Place::Hand]
                && let Some(slot) = d.about.sole()
                && let Some(card) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_may_put_onto_battlefield_title(card.name(t));
        }
        // "You may instead create that many tokens that are copies of enchanted permanent": a
        // yes or no whose tokens reach the battlefield either way.
        Purpose::May
            if d.prompt.places == [Place::Battlefield, Place::Battlefield]
                && let Some(slot) = d.about.sole()
                && let Some(copied) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_may_copy_tokens_title(copied.name(t));
            view.words.yes = Msg::prompt_may_copy_tokens_yes();
        }
        Purpose::May if super::attacked::names_attacked(&d.prompt) => {
            super::attacked::word(view, obs, d);
        }
        Purpose::MayPrevent => super::prevention::word(view, t, obs, d),
        Purpose::GuessCardInHand => super::named_guess::word(view, t, d),
        Purpose::ChoosePlayer => super::redistribution::word(view, obs, d),
        Purpose::Choose if let Some(title) = choice_cost_title(t, obs) => {
            view.title = title;
        }
        // The cards and permanents lie in several zones, so the prompt is of none of them: what
        // lies out of sight is laid out in one tray with the rest.
        Purpose::Choose if d.prompt.exiles_one_of_own() => {
            view.title = Msg::prompt_choose_title(1);
            view.subtitle = Msg::prompt_choose_exile_own();
            view.from = None;
        }
        Purpose::Choose if d.prompt.places == [Place::Graveyard, Place::Battlefield] => {
            view.subtitle = Msg::prompt_choose_graveyard();
        }
        Purpose::Choose if holes.what.is_none() && chooses_creature(t, obs, d) => {
            view.title = Msg::prompt_choose_creature();
        }
        Purpose::SearchPair
            if let Some(ability) = obs.resolving_ability(t)
                && let Some(vellum_card::Filter::AnyOf(kinds @ ([_, _] | [_, _, _]))) =
                    d.filter.and_then(|ix| ability.filter_at(ix)) =>
        {
            let words = obs
                .stack()
                .last()
                .map_or(vellum_card::Words::NONE, |entry| obs.entry_words(entry));
            let name =
                |kind: &vellum_card::Filter| vellum_card_text::render_card_filter(*kind, &words);
            view.title = match kinds {
                [a, b, c] => {
                    // "A black, a green, and a blue card": the noun they share is said once.
                    let [mut a, mut b, c] = [name(a), name(b), name(c)];
                    if [&a, &b, &c].iter().all(|each| each.ends_with(" card")) {
                        a.truncate(a.len() - " card".len());
                        b.truncate(b.len() - " card".len());
                    }
                    Msg::prompt_search_three(a, b, c)
                }
                [a, b, ..] => Msg::prompt_search_pair(name(a), name(b)),
                _ => unreachable!("two or three kinds"),
            };
        }
        // "Put lore counters on {name}.", of the permanent that gets them.
        Purpose::PutCounters
            if let Some(kind) = d.prompt.counter_kind()
                && let Some(permanent) = d.about.sole().and_then(|slot| obs.copiable(slot)) =>
        {
            view.title = Msg::prompt_put_counters_title(kind.name(), permanent.name(t));
        }
        // "Attach {name} to a Samurai.", of the Equipment the pick before took.
        Purpose::AttachTo
            if let Some(what) = holes.what
                && let Some(slot) = d.about.sole()
                && let Some(equipment) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_attach_to_title(equipment.name(t), what);
        }
        Purpose::EncodeCreature
            if let Some(card) = d.about.sole().and_then(|slot| obs.copiable(slot)) =>
        {
            view.title = Msg::prompt_encode_creature_title(card.name(t));
        }
        Purpose::CastEncodedCopy
            if let Some(card) = d.about.sole().and_then(|slot| obs.copiable(slot)) =>
        {
            view.subtitle = Msg::prompt_cast_encoded_copy_named(card.name(t));
        }
        Purpose::SearchDifferentNames if let Some(filter) = holes.what => {
            view.title = Msg::prompt_search_distinct(holes.most.into(), filter);
        }
        Purpose::SearchDifferentPowers if let Some(filter) = holes.what => {
            view.title = Msg::prompt_search_distinct_powers(holes.most.into(), filter);
        }
        _ => {}
    }
}

/// "An opponent chooses one of those piles": the first pile, the cards the question is about, which
/// lie face down where the cards were not all revealed ([`Purpose::ChoosePile`]), and then the
/// second, the other cards the controller of the ability separated. Those lie
/// on top of the controller's library until a pile is chosen (see CR 700.3c). Arena labels them
/// "Pile 1" and "Pile 2" (`QPaMM489gGE 1:01:24`).
fn show_piles<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some(controller) = obs.resolving_controller() else {
        return;
    };
    let exiled = d.prompt.purpose == Purpose::ExiledPiles;
    let up = match d.prompt.separated_permanents_of() {
        Some(player) => slots(separated_permanents(t, obs, d, (controller, player))),
        None if exiled => slots(other_exiled_pile(obs, d)),
        None => slots(
            (obs.shown().library_cards_from_top(controller))
                .take(usize::from(d.prompt.count))
                .filter(|&slot| !d.about.contains(slot)),
        ),
    };
    let pile = |label, cards, face_down| Pile {
        place: None,
        label,
        cards,
        exactly: None,
        closed: true,
        face_down,
    };
    view.body = ShapeBody::Mode {
        about: view.about.clone(),
        piles: vec![
            pile(
                crate::prompt::wording::pile_option(0),
                view.about.clone(),
                d.prompt.purpose == Purpose::ChoosePile
                    || (exiled && d.prompt.part == Part::Second),
            ),
            pile(crate::prompt::wording::pile_option(1), up, false),
        ],
        selection: None,
        displays: Vec::new(),
    };
}

/// The cards exiled with what is resolving, but those the question is about: the other pile of
/// two exiled face down ([`Purpose::ExiledPiles`]).
fn other_exiled_pile<L: Layout>(obs: Observation<'_, L>, d: &Decision<L>) -> Vec<L::Slot> {
    let linked = obs
        .resolving_entry()
        .and_then(vellum_engine::state::StackEntry::object)
        .map_or_else(Default::default, |source| {
            obs.shown().linked(LinkKind::ExiledWith, source)
        });
    let other = linked.filter(|slot| !d.about.contains(slot));
    other.fold(Vec::new(), |mut slots, slot| {
        slots.push(slot);
        slots
    })
}

/// The permanents of `player` in the second of two piles that the ability `controller` controls had
/// separated: those its filter accepts, but the first pile's.
fn separated_permanents<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    (controller, player): (Seat, Seat),
) -> impl Iterator<Item = L::Slot> {
    let s = obs.shown();
    let among = (obs.resolving_ability(t))
        .and_then(|ability| ability.filter_at(d.filter?))
        .unwrap_or(vellum_card::Filter::Any);
    let words =
        (obs.stack().last()).map_or(vellum_card::Words::NONE, |entry| obs.entry_words(entry));
    let separated: Vec<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player && !d.about.contains(slot))
        .filter(|&slot| among.matches(s, t, slot, controller, &words))
        .collect();
    separated.into_iter()
}

/// Whether `d` offers to submit the modes chosen so far.
fn offers_pass<L: Layout>(d: &Decision<L>) -> bool {
    (0..d.len()).any(|i| {
        let index = u16::try_from(i).expect("a spell has at most eight modes");
        matches!(d.candidates.option(Choice(index)), Some(Opt::Pass))
    })
}

/// Unavailable modes keep their rules text, but have no decision index to answer with.
fn show_modes<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    holes: &Holes<'_>,
) {
    use crate::protocol::rules_text::{choosing_modes, mode_label};
    let Some((_, modal, picks)) = choosing_modes(t, obs) else {
        return;
    };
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
    let range =
        !modal.spree && modal.extra.is_none() && modal.choose.is_range() && budget.is_none();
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

/// A venture into a room that leads to more than one is chosen in the chooser a modal spell's
/// modes use, one option for each room the venture marker may move to, each its name and text.
/// The same chooser lists dungeons, learn actions, alternative costs, counter kinds, tokens to
/// create, cards to copy, forms, anchor words, each with the abilities it gives, the chapters a
/// Saga may start on, doors, options of a vote and the instructions of "[do this] or [do that]".
fn show_choices<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    use crate::prompt::wording;
    use crate::protocol::rules_text::{dungeon_path_rooms, room_label};
    let purpose = d.prompt.purpose;
    if purpose == Purpose::OneOf && d.candidates.options().any(|o| o == Opt::Done) {
        view.words.confirm = Msg::prompt_decline();
    }
    let options: Vec<ModeOption> = (0..d.len())
        .filter_map(|i| {
            let index = u16::try_from(i).ok()?;
            let option = d.candidates.option(Choice(index))?;
            if let Some(label) = crate::protocol::choice_label(t, obs, d, option) {
                let (token_printing, face_down) = crate::protocol::returned_face(t, obs, d, option);
                return Some(ModeOption {
                    label,
                    candidate: Some(index),
                    additional_cost: None,
                    name: None,
                    pawprints: None,
                    token_printing,
                    face_down,
                });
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
            })
        })
        .collect();
    if options.is_empty() {
        return;
    }
    view.body = choose_one_of(view.about.clone(), options);
}

/// The two answers of a fabricate or endure question, in the chooser a modal ability's modes use
/// (`HZqIS7wFshc` 9:03.5, `nvFECVD1Sfg` 21:05.5). The rules ask a yes or no: the yes puts the
/// counters on the permanent the question is about and the no creates the tokens.
fn show_counters_or_tokens<L: Layout>(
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

/// A library pick that may take cards a filter describes into the hand names the filter under
/// the chooser's heading, which says how many may be taken ("Choose One", "Choose Up To
/// Two"): where every card looked at is public, as a card to put into
/// the hand; where the look is private, as a card to reveal, since the engine reveals the card
/// taken from a private look (`may_take_from_look` in `vellum_rules`).
fn word_revealed_pick<L: Layout>(
    view: &mut PromptView,
    holes: &Holes<'_>,
    prompt: Prompt,
    obs: Observation<'_, L>,
    player: Seat,
) {
    if prompt.purpose == Purpose::Look
        && prompt.part == Part::Whether
        && prompt.places[0] == Place::Hand
        && view.from.is_some_and(|from| from.zone == ZoneName::Library)
        && prompt.count != 0
        && let Some(what) = holes.what
    {
        let state = obs.shown();
        let public = state
            .library_cards_from_top(player)
            .take(usize::from(prompt.count))
            .all(|slot| {
                state
                    .seated()
                    .in_seat_order()
                    .all(|seat| state.knows(seat, slot))
            });
        view.title = Msg::prompt_look_reveal_title(i64::from(holes.most));
        view.subtitle = if public {
            Msg::prompt_look_reveal_subtitle(what)
        } else {
            Msg::prompt_look_reveal_reveal(what)
        };
    }
}

/// A mandatory choice such as bolster has no printed filter to name the creatures.
/// Check every candidate so a mixed pick or a card in another zone keeps its wording.
fn chooses_creature<L: Layout>(t: &GameTable, obs: Observation<'_, L>, d: &Decision<L>) -> bool {
    let vellum_engine::Candidates::Objects(slots) = &d.candidates else {
        return false;
    };
    d.kind == DecisionKind::ChooseObject
        && d.prompt.most == 1
        && !slots.is_empty()
        && slots.all(|slot| {
            obs.object(slot).zone() == Zone::Battlefield
                && obs.shown().types(t, slot).contains(Types::CREATURE)
        })
}

/// Only a pick confined to the hand is always a reveal. A mixed cost still
/// asks which object to choose, including its battlefield alternative.
fn choice_cost_title<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Option<Msg> {
    // "Reveal two cards that share a color.", as the cost says it.
    if let Some((_, chosen, words)) = vellum_engine::chosen_cost_being_paid(obs.shown(), t)
        && let vellum_card::Measure::SharedColor(_) = chosen.measure
    {
        let cards = vellum_card_text::render_cost_cards(*chosen, &words)?;
        return Some(Msg::prompt_reveal_cost_pick(format!(
            "{cards} that share a color"
        )));
    }
    let (objects, words) = vellum_engine::objects_being_chosen(obs.shown(), t)?;
    let what = vellum_card_text::render_choosable(*objects, &words)?;
    Some(match objects {
        vellum_card::Objects::All {
            zone: Zone::Hand, ..
        } => Msg::prompt_reveal_cost_pick(what),
        _ => Msg::prompt_choose_from_exile(what),
    })
}

/// The filter stands below the title when the player picks one card from an opponent's hand.
fn word_hand_pick(view: &mut PromptView, holes: &Holes<'_>) {
    if view.purpose == Purpose::Choose
        && holes.most <= 1
        && (view.from).is_some_and(|lies| lies.zone == ZoneName::Hand && lies.player != Side::YOU)
    {
        view.subtitle = holes
            .what
            .map_or_else(Msg::default, Msg::prompt_choose_from_hand);
    }
}

/// The prompt of a halt ([`DecisionView::halt`](crate::protocol::DecisionView::halt)): a
/// priority the session asks where the engine asks nothing, with passing its one answer.
pub fn halt_prompt() -> PromptView {
    worded(&Prompt::new(Purpose::Priority), None, &Holes::default())
}

/// The choice among the ways to use the card in `slot`, which a click on it opens over a priority (`Purpose::Act`), before its state: its buttons
/// are the ways ([`Mode::act`](super::mode::Mode::act)).
pub fn act_prompt(slot: ObjectId) -> PromptView {
    PromptView {
        about: vec![slot],
        ..worded(&Prompt::new(Purpose::Act), None, &Holes::default())
    }
}

/// `prompt` in the table's words, about no object, before the session holds any state of it.
fn worded(prompt: &Prompt, zone: Option<Zone>, holes: &Holes) -> PromptView {
    let said = holes.said(prompt, zone);
    PromptView {
        revision: 0,
        purpose: prompt.purpose,
        part: prompt.part.into(),
        title: said.title,
        subtitle: said.subtitle,
        words: Words {
            confirm: said.confirm,
            counted: said.counted,
            decline: said.decline,
            yes: said.yes,
            no: said.no,
            auto: said.auto,
            cancel: cancel_word(prompt.purpose),
            piles: end_words(prompt)
                .unwrap_or_else(|| prompt.places.map(|place| pile_word(prompt.purpose, place))),
        },
        count: (prompt.count > 0).then_some(prompt.count),
        about: Vec::new(),
        from: None,
        tray_groups: Vec::new(),
        marks: Vec::new(),
        unmarked_clicks: Vec::new(),
        previews: Vec::new(),
        combat_shares: Vec::new(),
        buttons: Vec::new(),
        body: ShapeBody::Candidates,
    }
}

/// A graveyard exile payment is collect evidence when it asks for total mana value. The
/// optional resolution asks for that total directly, with no casting cost in progress.
pub(super) fn evidence_needed<L: Layout>(
    record: Prompt,
    shown: &State<L>,
    t: &GameTable,
    resolving: bool,
) -> Option<u16> {
    if record.purpose != Purpose::ExileCost || record.count == 0 {
        return None;
    }
    match vellum_engine::chosen_cost_being_paid(shown, t) {
        Some((_, chosen, _)) => match chosen.measure {
            Measure::TotalManaValue(need) => Some(u16::from(need)),
            _ => None,
        },
        None if resolving => Some(record.count),
        None => None,
    }
}
