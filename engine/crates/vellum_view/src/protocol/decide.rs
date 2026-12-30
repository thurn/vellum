//! Building the open decision, its refusals and what passing leads to.

use vellum_card::{Behavior, Effect, Filter, Objects, Rewrite, Words};
use vellum_card_text::{
    opponents_exiled_counter_card, render_card_filter, render_card_filter_plural,
    render_card_filter_with_x, render_cast_choice, render_cost_permanents, render_counters_taken,
    render_divided_recipients, render_materials, render_optional_card_filter,
    render_optional_target_subject, render_tapped_permanents, render_target_subject,
};
use vellum_engine::card::{CostAction, Measure, Part, Players, Purpose, TargetKind};
use vellum_engine::layout::Queue;
use vellum_engine::state::{CastStep, Pending, StackEntry, TurnStep};
use vellum_engine::{
    Candidates, Decision, DecisionKind, GameTable, Layout, NextStop, Observation, Opt, Refusal,
    SlotId, UnsignedNumber as _, Zone, ZoneKey, attack_refusal, can_declare_blockers,
    next_step_stop, next_stop, refusal,
};
use vellum_messages::Msg;

use super::asker::{
    any_number_what, decision_does, exiled_with_what, several_targets_what, targeting_face,
};
use super::candidates::{additional_cost_label, asks_additional_cost};
use super::costs::settles_x;
use super::subject::{names_its_subject, one_subject};
use super::{
    Candidate, CandidateView, CastingName, DecisionId, DecisionView, Kind, PassTo, RefusalView,
    Refused, StackItem, StopsSetting, candidate, card_label, catalog_label, choice_label, name,
    shown, side, stack_item,
};
use super::{ObjectId, optional};
use crate::prompt::wording::Does;
use crate::prompt::{halt_prompt, prompt_view};

fn decision_candidates<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Vec<CandidateView> {
    match &d.candidates {
        Candidates::Objects(_) => (d.object_candidates())
            .map(|slot| CandidateView {
                label: card_label(name(t, obs, slot)),
                option: Candidate::Object {
                    slot: ObjectId(slot.num()),
                },
                payments: Vec::new(),
                blocks: Vec::new(),
                nth: None,
                text: None,
                targets: Vec::new(),
            })
            .collect(),
        Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => {
            // An offer to cast a card for counters says how many each cast takes.
            let counters = (d.kind == DecisionKind::CastOffer)
                .then(|| super::asker::cast_offered_for(t, resolving))
                .flatten();
            let mut candidates: Vec<_> = d
                .candidates
                .options()
                .map(|o| {
                    let mut view = match counters {
                        Some(kind) => super::candidates::offered_for_counters(t, obs, o, kind),
                        None => candidate(t, obs, o),
                    };
                    if asks_additional_cost(obs, d)
                        && let Opt::Number(index) = o
                        && let Some(label) = additional_cost_label(t, obs, index.to_u8_saturating())
                    {
                        view.label = label;
                    } else if let Some(label) = catalog_label(t, obs, d, o) {
                        view.label = Msg::literal(label);
                    } else if let Some(label) = choice_label(t, obs, d, o) {
                        view.label = label;
                    }
                    view
                })
                .collect();
            if d.kind == DecisionKind::Priority
                && let Candidates::Options(opts) = &d.candidates
            {
                cast_choice_rules(t, obs, opts.as_slice(), &mut candidates);
            }
            candidates
        }
    }
}

pub(super) fn decision_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    id: DecisionId,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
    stops: StopsSetting,
) -> DecisionView {
    let mut candidates = decision_candidates(t, obs, d, resolving);
    let item = resolving.map(|e| stack_item(t, obs, e));
    // What asks, by name: the ability resolving, or the spell.
    let asker = match (&item, resolving) {
        // A question about a card that asks for itself names it: the card a permanent enters as
        // a copy of, the commander that may go to the command zone, or an entering card
        // choosing a value or what it enchants even when another spell or ability puts it
        // onto the battlefield.
        _ if matches!(
            d.prompt.purpose,
            Purpose::EnterAsCopy
                | Purpose::Enchant
                | Purpose::CommandZone
                | Purpose::ChoosePlayer
                | Purpose::BasicLandType
                | Purpose::Color
        ) && let Some(source) = d.about.sole().and_then(|slot| name(t, obs, slot)) =>
        {
            Some(source)
        }
        // A fight names the deciding player's creature: "Have Kraul Harpooner fight that
        // creature?"
        _ if d.prompt.purpose == Purpose::Fight => d
            .about
            .filter(|slot| obs.controller(slot) == d.player)
            .min(|slot| slot)
            .and_then(|slot| name(t, obs, slot)),
        (Some(StackItem::Ability { name, .. }), _) => Some(name.as_str()),
        (Some(StackItem::Spell { .. }), Some(e)) => e.object().and_then(|r| name(t, obs, r.slot)),
        _ => None,
    };
    let does = decision_does(t, obs, d, resolving);
    let what =
        if d.prompt.purpose == Purpose::May && matches!(does, Does::Transform | Does::Convert) {
            d.about
                .sole()
                .and_then(|slot| name(t, obs, slot))
                .map(str::to_owned)
        } else {
            super::rules_text::beheld(t, obs)
                .or_else(|| super::asker::championed_what(t, obs, d, resolving))
                .or_else(|| decision_what(t, obs, d, resolving))
        };
    let mut prompt = prompt_view(t, obs, d, asker, what.as_deref(), does);
    super::asker::word_look_total(&mut prompt, t, obs, d, resolving);
    let source = super::asker::decision_source(obs, d, resolving);
    // During assignment the sculptor is on the battlefield. Give its name below the
    // instruction. During resolution its ability already identifies it on the stack.
    if d.prompt.purpose == Purpose::Sector
        && !d.about.is_empty()
        && let crate::prompt::ShapeBody::Mode {
            selection: Some(selection),
            ..
        } = &mut prompt.body
    {
        selection.shared = source
            .and_then(|slot| name(t, obs, slot))
            .map(str::to_owned);
    }
    // An offer to cast asks in the words of the sentence that makes it, as "Cast the exiled
    // card without paying its mana cost?" (`_R14oAqrau4 30:05.0`).
    if d.prompt.purpose == Purpose::CastOffer
        && !matches!(does, Does::PlayCard | Does::Discover | Does::Siege)
        && let Some(question) = asker.and_then(super::rules_text::cast_offer_question)
    {
        prompt.subtitle = Msg::prompt_cast_offer_question(question);
    }
    // A target on a stack ability uses the fallback candidate buttons. The first candidate
    // keeps the original target, just as Decline does on a table pick.
    if d.prompt.purpose == Purpose::Retarget
        && let Some(kept) = candidates.first_mut()
    {
        kept.label.clone_from(&prompt.words.decline);
    }
    DecisionView {
        id,
        kind: d.kind.into(),
        candidates,
        prompt: Box::new(prompt),
        resolving: item,
        pass_to: (d.kind == DecisionKind::Priority).then(|| wire_pass_to(pass_to(t, obs, stops))),
        pass_on: if d.kind == DecisionKind::Priority {
            pass_on(t, obs, stops).map(wire_pass_to)
        } else {
            None
        },
        source: source.map(|slot| ObjectId(slot.num())),
        halt: false,
        cancellable: false,
        undo: 0,
        undo_depth: 0,
        // The viewer's own hand or creatures say nothing of a decision they make for another player.
        refused: if d.player == obs.viewer() {
            match d.kind {
                DecisionKind::Priority => refused(t, obs),
                DecisionKind::Attacker => attack_refused(t, obs),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        },
        acting_for: (d.player != obs.viewer()).then(|| side(obs, d.player)),
        shortcuts: Vec::new(),
    }
}

/// When an alternative cost without a keyword is offered, the chooser omits its paragraph
/// from casts of that face that do not pay it, as it omits the line of a gift that a cast
/// does not promise. The face-up cast of a card with morph, megamorph or disguise leaves that
/// line out too, whether or not the face-down cast can be paid for now, because the chooser
/// shows both (`VBLoMG5n7uQ 23:23.5`).
fn cast_choice_rules<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    options: &[Opt<L>],
    candidates: &mut [CandidateView],
) {
    let alternatives: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| match &candidate.option {
            Candidate::Cast {
                slot,
                face,
                casting_costs,
                ..
            } if casting_costs
                .iter()
                .any(|cost| cost.kind == CastingName::Alternative) =>
            {
                Some((*slot, *face))
            }
            _ => None,
        })
        .collect();
    for (candidate, option) in candidates.iter_mut().zip(options) {
        if let Opt::Cast { slot, face, costs } = *option
            && let Some(card) = obs.card(slot)
            && (alternatives.contains(&(ObjectId::of(slot), face.get()))
                || (t.def(card).face(face).casting.iter())
                    .any(|option| option.face_down_cast().is_some()))
        {
            candidate.text = render_cast_choice(t.def(card), face, costs, &obs.words_of(slot));
        }
    }
    super::keyword_line::omit_from_choices(t, obs, options, candidates);
}

/// The cards in the viewer's hand, or in an opponent's that they may play cards from, which they may neither cast nor play as a land at their priority
/// ([`DecisionView::refused`]).
pub(super) fn refused<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Vec<Refused> {
    let theirs = vellum_engine::playable_from_their_hand(obs.shown(), t, obs.viewer());
    crate::protocol::slots_by_id(obs.zone(ZoneKey::Of(obs.viewer(), Zone::Hand)) | theirs)
        .filter_map(|slot| {
            let reason = match refusal(obs, t, slot)? {
                Refusal::Timing { by } => RefusalView::Timing {
                    by: by.map(|permanent| ObjectId(permanent.slot().num())),
                },
                Refusal::LandPlayed => RefusalView::LandPlayed,
                Refusal::Mana => RefusalView::Mana,
                Refusal::Cost => RefusalView::Cost,
                Refusal::Target => RefusalView::Target,
                Refusal::Tapped => RefusalView::Tapped,
                Refusal::SummoningSickness => RefusalView::SummoningSickness,
                Refusal::CantAttack => RefusalView::CantAttack,
                Refusal::DefenderNeeds(subtype) => RefusalView::DefenderNeeds {
                    subtype: format!("{subtype:?}"),
                },
            };
            Some(Refused {
                slot: ObjectId(slot.num()),
                reason,
            })
        })
        .collect()
}

/// The creatures the viewer controls that may not be declared as attackers now
/// ([`DecisionView::refused`]).
fn attack_refused<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Vec<Refused> {
    crate::protocol::slots_by_id(obs.zone(ZoneKey::Of(obs.viewer(), Zone::Battlefield)))
        .filter_map(|slot| {
            let reason = match attack_refusal(obs, t, slot)? {
                Refusal::Tapped => RefusalView::Tapped,
                Refusal::SummoningSickness => RefusalView::SummoningSickness,
                Refusal::CantAttack => RefusalView::CantAttack,
                Refusal::DefenderNeeds(subtype) => RefusalView::DefenderNeeds {
                    subtype: format!("{subtype:?}"),
                },
                Refusal::Timing { .. }
                | Refusal::LandPlayed
                | Refusal::Mana
                | Refusal::Cost
                | Refusal::Target => return None,
            };
            Some(Refused {
                slot: ObjectId(slot.num()),
                reason,
            })
        })
        .collect()
}

/// A halt ([`DecisionView::halt`]): priority with passing its one candidate.
pub(super) fn halt_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    id: DecisionId,
    stops: StopsSetting,
) -> DecisionView {
    DecisionView {
        id,
        kind: Kind::Priority,
        candidates: vec![CandidateView {
            label: Msg::prompt_pass(),
            option: Candidate::Pass,
            payments: Vec::new(),
            blocks: Vec::new(),
            nth: None,
            text: None,
            targets: Vec::new(),
        }],
        resolving: None,
        prompt: Box::new(halt_prompt()),
        pass_to: Some(wire_pass_to(pass_to(t, obs, stops))),
        pass_on: None,
        source: None,
        halt: true,
        cancellable: false,
        undo: 0,
        undo_depth: 0,
        refused: refused(t, obs),
        acting_for: None,
        shortcuts: Vec::new(),
    }
}

/// [`DecisionView::pass_to`]: the engine's [`next_stop`], less the declare blockers step for a
/// defender with nothing to block with under the smart stops ([`skip_idle_blocks`]).
pub(super) fn pass_to<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    stops: StopsSetting,
) -> NextStop {
    skip_idle_blocks(
        t,
        obs,
        stops,
        next_stop(t, obs, stops.stops(), stops.step_stops()),
    )
}

/// [`DecisionView::pass_on`]: where the viewer's next stop in a later step is, when passing
/// would stop them again in this one, for the stack resolving or for combat damage.
pub fn pass_on<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    stops: StopsSetting,
) -> Option<NextStop> {
    match pass_to(t, obs, stops) {
        NextStop::Resolve | NextStop::CombatDamage => {
            let later = next_step_stop(t, obs, stops.step_stops(), None);
            Some(skip_idle_blocks(t, obs, stops, later))
        }
        NextStop::Step(..) | NextStop::NextTurn => None,
    }
}

/// `next` less the declare blockers step for a defender with nothing to block with under the
/// smart stops. The session passes them through it, as no creature blocks ([`crate::Game`]),
/// on to their next stop after it: by default the end step, as the postcombat main phase is
/// the active player's.
fn skip_idle_blocks<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    stops: StopsSetting,
    next: NextStop,
) -> NextStop {
    match next {
        NextStop::Step(TurnStep::DeclareBlockers, target)
            if !stops.full_control
                && obs.turn().active() != obs.viewer()
                && !can_declare_blockers(obs, t) =>
        {
            next_step_stop(t, obs, stops.step_stops(), Some(target))
        }
        next => next,
    }
}

/// Where passing priority takes the viewer, as the wire names it.
fn wire_pass_to(next: NextStop) -> PassTo {
    match next {
        NextStop::Resolve => PassTo::Resolve,
        NextStop::CombatDamage => PassTo::CombatDamage,
        NextStop::Step(step, _) => PassTo::Step { step: step.into() },
        NextStop::NextTurn => PassTo::NextTurn,
    }
}

/// [`pending_target_spec`] of the spell or ability `obs` shows on top of the stack.
fn announced_target<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
) -> Option<(vellum_card::TargetSpec, vellum_card::Words)> {
    pending_target_spec(t, obs.shown(), obs.stack().last()?)
}

/// The current target spec of `entry`, the spell or ability being announced.
pub(crate) fn pending_target_spec<L: Layout>(
    t: &GameTable,
    shown: &vellum_engine::State<L>,
    entry: &vellum_engine::state::StackEntry<L>,
) -> Option<(vellum_card::TargetSpec, vellum_card::Words)> {
    let Pending::Casting(casting) = shown.pending() else {
        return None;
    };
    let spec_ix = match casting.step {
        CastStep::Divide { place, .. } | CastStep::DivideTotal { place, .. } => {
            entry.targets.as_slice().get(place.index())?.spec()
        }
        _ => casting.spec,
    };
    let spec = *match entry.ability_in(t)?.targets_or_modes() {
        Ok(specs) => specs.get(spec_ix.index())?,
        Err(modal) => {
            let picks = shown.entry_modes(entry);
            let (mode, local) = modal.target(picks, spec_ix)?;
            mode.targets.get(local.index())?
        }
    };
    Some((spec, shown.entry_words(entry)))
}

/// What a pick of one target names, with its article: "a creature", "a player", "a spell".
/// "Up to one target" asks how many targets first (none or one), which the table folds into
/// the pick: it names its target without an article, for the prompt's "Target up to one
/// player." (`prompt-target`'s `.up-to-one`). None for "any target", which has no noun.
fn one_target_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    let (spec, words) = announced_target(t, obs)?;
    let optional = d.kind == DecisionKind::TargetCount;
    if !optional && d.prompt.part != Part::Pick {
        return None;
    }
    // The chooser shows the graveyard, so the words leave it out.
    let card = spec.kind == TargetKind::GraveyardCard;
    match (card, optional) {
        (true, true) => Some(render_optional_card_filter(spec.filter, &words)),
        (true, false) => Some(render_card_filter(spec.filter, &words)),
        (false, true) => render_optional_target_subject(spec, &words, targeting_face(t, obs)),
        (false, false) => render_target_subject(spec, &words, targeting_face(t, obs)),
    }
}

/// What a cost being paid says the objects it takes are: "two creatures", "a blue card".
fn paid_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    prompt: vellum_card::Prompt,
    (action, chosen, words): (CostAction, &vellum_card::Chosen, vellum_card::Words),
) -> Option<String> {
    // What is left to pay with, of the number the cost takes. "One or more artifacts" stays as
    // it is however many could be picked, and so does "a Swamp and a Forest" until one is.
    let left = vellum_card::Chosen {
        measure: match chosen.measure {
            measure @ (Measure::AtLeast(_) | Measure::TotalManaValueX) => measure,
            measure @ Measure::EachOf(kinds)
                if action == CostAction::Sacrifice && kinds.len() == usize::from(prompt.most) =>
            {
                measure
            }
            Measure::DifferentNames(_) => {
                Measure::DifferentNames(u8::try_from(prompt.most).unwrap_or(u8::MAX))
            }
            Measure::SameName(_) => Measure::SameName(u8::try_from(prompt.most).unwrap_or(u8::MAX)),
            Measure::SharedCardType(_) => {
                Measure::SharedCardType(u8::try_from(prompt.most).unwrap_or(u8::MAX))
            }
            Measure::SharedColor(_) => {
                Measure::SharedColor(u8::try_from(prompt.most).unwrap_or(u8::MAX))
            }
            _ => Measure::Count(u8::try_from(prompt.most).unwrap_or(u8::MAX)),
        },
        ..*chosen
    };
    let words = &words;
    if vellum_engine::choosing_materials(obs.shown(), t) {
        return render_materials(left, words);
    }
    match (prompt.purpose, action) {
        (Purpose::ReturnToHandCost, CostAction::ReturnToHand | CostAction::BeamUp { .. }) => {
            // The title says "you control" itself, as Arena's "Return an Island you
            // control to its owner's hand." does, so a filter that names its
            // controller, as ninjutsu's does, is not said twice.
            render_cost_permanents(left, words).map(|what| {
                match what.strip_suffix(" you control") {
                    Some(shorter) => shorter.to_owned(),
                    None => what,
                }
            })
        }
        // "Sacrifice a creature.": the creature chosen settles X, and only those that may be
        // chosen light up, so the title leaves out "another" and "with mana value X".
        (Purpose::Sacrifice, CostAction::Sacrifice) if settles_x(chosen.filter) => {
            let kind = if let Filter::All(parts) = chosen.filter {
                (parts.iter().copied()).find(|part| matches!(part, Filter::Types(_)))
            } else {
                None
            };
            let filter = kind.unwrap_or(chosen.filter);
            let plain = vellum_card::Chosen {
                filter,
                other: false,
                ..left
            };
            render_cost_permanents(plain, words)
        }
        (Purpose::Sacrifice, CostAction::Sacrifice) => render_cost_permanents(left, words),
        (Purpose::RemoveCountersAmong, _) => {
            render_counters_taken(action, left, prompt.count, words)
        }
        // "Untap two tapped creatures you control.", as the cost says it.
        (Purpose::UntapCost, CostAction::Untap) => {
            vellum_card_text::render_untapped_permanents(left, words)
        }
        // "Exile one or more other artifacts you control with total mana value 5.": the X
        // announced stands for the cost's own "X".
        (Purpose::ExileCost, CostAction::Exile) if chosen.measure == Measure::TotalManaValueX => {
            render_cost_permanents(left, words)
                .map(|what| format!("{what} with total mana value {}", prompt.count))
        }
        // "Exile black cards with 15 or more mana symbols."
        (Purpose::ExileCost, CostAction::Exile)
            if matches!(chosen.measure, Measure::ManaSymbols(..)) =>
        {
            let what = render_card_filter(chosen.filter, words);
            Some(format!("{what} with {} or more mana symbols", prompt.count))
        }
        // "Exile a creature you control.": permanents, as the cost's own text names them.
        (Purpose::ExileCost | Purpose::ExileOtherCost, CostAction::Exile)
            if chosen.zone == Zone::Battlefield =>
        {
            render_cost_permanents(left, words)
        }
        // "Exile an instant or sorcery spell you control.": the spells on the stack.
        (Purpose::ExileCost, CostAction::Exile) if chosen.zone == Zone::Stack => {
            vellum_card_text::render_cost_spells(left, words)
        }
        // Retrace's "Discard a land card." (Arena, `IEXcjBn3BXk 32:07.5`) names its cards
        // as an exile cost does.
        (Purpose::Discard, CostAction::Discard | CostAction::PutOnTop)
        | (Purpose::ExileCost | Purpose::ExileOtherCost, CostAction::Exile) => {
            Some(render_card_filter(chosen.filter, words))
        }
        _ => None,
    }
}

/// What the asker's filter or target spec says a prompt's candidates are, for `{what}`.
fn decision_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    if let Some(said) = any_number_what(t, obs, d, resolving) {
        return Some(said);
    }
    if d.prompt.purpose == Purpose::Process {
        return exiled_with_what(t, obs);
    }
    if matches!(
        d.prompt.purpose,
        Purpose::ReturnToHandCost
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::Sacrifice
            | Purpose::RemoveCountersAmong
            | Purpose::UntapCost
            | Purpose::Discard
    ) {
        let paying = vellum_engine::chosen_cost_being_paid(obs.shown(), t);
        // Asked as an ability resolves, it pays no cost: the decision's filter names the objects.
        if let (None, Purpose::Sacrifice | Purpose::ReturnToHandCost) = (paying, d.prompt.purpose) {
            return resolved_filter_what(t, obs, d, resolving);
        }
        // A discard that no cost asks falls through to the questions below.
        if paying.is_some() || d.prompt.purpose != Purpose::Discard {
            return paid_what(t, obs, d.prompt, paying?);
        }
    }
    if matches!(d.prompt.purpose, Purpose::TapCost | Purpose::TapX)
        && let Some(what) = super::asker::tap_cost_what(t, obs, d)
    {
        return Some(what);
    }
    if matches!(
        d.prompt.purpose,
        Purpose::DivideDamage | Purpose::DistributeCounters
    ) {
        return announced_target(t, obs).map(|(spec, words)| {
            render_divided_recipients(
                spec,
                u8::try_from(d.prompt.count).unwrap_or(u8::MAX),
                &words,
                true,
            )
        });
    }
    if d.prompt.purpose == Purpose::EnterAsCopy {
        return entering_copy_what(t, obs, d.about.sole()?);
    }
    // Name the permanent that would take damage or receive a sector.
    if names_its_subject(d) {
        return name(t, obs, one_subject(d)?).map(str::to_owned);
    }
    if d.prompt.purpose == Purpose::May {
        return optional::words(t, obs, resolving?);
    }
    if d.prompt.purpose == Purpose::Target && d.prompt.most == 1 {
        return one_target_what(t, obs, d);
    }
    if d.prompt.purpose == Purpose::Target && d.prompt.most > 1 {
        return several_targets_what(t, obs, d);
    }
    // Ward's sacrifice names the permanents its cost does: "Sacrifice two permanents?"
    // (Arena, `kQSea5k5YQs 9:56.0`).
    if d.prompt.purpose == Purpose::Sacrifice
        && let Some(e) = resolving
        && let Some(cost) = e.ability_in(t).and_then(vellum_card::Ability::ward_cost)
        && let [vellum_card::CostPart::Chosen(CostAction::Sacrifice, chosen)] = cost.parts()
    {
        return render_cost_permanents(*chosen, &obs.shown().entry_words(e));
    }
    // Ward's discard names its cards the same way: "Discard a land card?".
    if d.prompt.purpose == Purpose::Discard
        && let Some(e) = resolving
        && let Some(cost) = e.ability_in(t).and_then(vellum_card::Ability::ward_cost)
        && let [vellum_card::CostPart::Chosen(CostAction::Discard, chosen)] = cost.parts()
    {
        return Some(render_card_filter(
            chosen.filter,
            &obs.shown().entry_words(e),
        ));
    }
    // The cost a permanent spell asks as it enters, such as "discard a land card", names its
    // cards by the filter of the cost.
    if d.prompt.purpose == Purpose::Discard
        && let Some(e) = resolving
        && let Some(spell) = e.spell()
        && let Some((CostAction::Discard, chosen)) =
            vellum_engine::entering_cost(obs.shown(), t, spell.slot)
    {
        return Some(render_card_filter(
            chosen.filter,
            &obs.shown().entry_words(e),
        ));
    }
    // Permanents an effect offers to tap as it resolves: "two untapped creatures and/or
    // Treasures you control".
    if d.prompt.purpose == Purpose::TapCost
        && let Some(e) = resolving
        && let Some(filter) = d.filter.and_then(|ix| e.ability_in(t)?.filter_at(ix))
    {
        let n = u8::try_from(d.prompt.count).unwrap_or(u8::MAX);
        let words = obs.shown().entry_words(e);
        return Some(render_tapped_permanents(filter, n, &words));
    }
    // A choice from exile can name a filter over the entire zone, rather than filtering
    // one player's pile. In that case the decision carries no filter index.
    if d.prompt.purpose == Purpose::Choose
        && shown(obs, d).is_some_and(|slot| obs.object(slot).zone() == Zone::Exile)
        && let Some(subject) = resolving.and_then(|entry| exiled_counter_choice(t, entry))
    {
        return Some(subject);
    }
    resolved_filter_what(t, obs, d, resolving)
}

/// "A white Dragon", what one choice of a "for each color" takes.
fn of_color_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: &StackEntry<L>,
) -> Option<String> {
    let filter = resolving.ability_in(t)?.filter_at(d.filter?)?;
    let words = obs.shown().entry_words(resolving);
    let color = d.prompt.count;
    Some(vellum_card_text::render_permanent_of_color(
        filter, color, &words,
    ))
}

/// The name that every candidate of `d` has, with its article: "a Fish". A token named after its
/// subtypes is named without the word "Token" at the end.
fn shared_name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    let mut names = (0..d.len())
        .map(|i| d.candidates.object(vellum_engine::decision::Choice::at(i)))
        .map(|slot| super::name(t, obs, slot?));
    let first = names.next()??;
    let word = first.strip_suffix(" Token").unwrap_or(first);
    (names.all(|name| name == Some(first))).then(|| vellum_card_text::with_article(word))
}

/// What the permanent entering from `slot` may enter as a copy of: "a creature card".
fn entering_copy_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    face.abilities.iter().find_map(|ability| {
        if let Rewrite::EnterAsCopy { of, .. }
        | Rewrite::EnterAsCopyWithCounter { of, .. }
        | Rewrite::EnterAsCopyGaining { of, .. }
        | Rewrite::EnterAsCopyWithCounters { of, .. }
        | Rewrite::EnterAsCopyWithCopiedCounters { of, .. }
        | Rewrite::CopyOneExilePair { filter: of } = ability.replacement()?.rewrite
        {
            Some(render_card_filter(*of, &Words::NONE))
        } else {
            None
        }
    })
}

/// What the permanent entering from `slot` chooses as it enters
/// ([`Rewrite::ChoosePermanent`]), puts a counter on ([`Rewrite::PutCounterOnControlled`]) or
/// enters attached to ([`Rewrite::EntersAttachedToChosen`]):
/// "creature you control". Of a revealed card it names ([`Rewrite::NameFromHands`]), "a nonland
/// card".
fn chosen_as_enters_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    face.abilities.iter().find_map(|ability| {
        let what = |among: &Filter| {
            let zone = Zone::Battlefield;
            let filter = *among;
            let objects = vellum_card::Objects::All { zone, filter };
            vellum_card_text::render_choosable(objects, &Words::NONE)
        };
        if let Rewrite::ChoosePermanent { among, .. } = ability.replacement()?.rewrite {
            what(among)
        } else if let Rewrite::PutCounterOnControlled { among, .. }
        | Rewrite::EntersAttachedToChosen(among) = ability.replacement()?.rewrite
        {
            what(among).map(|what| format!("{what} you control"))
        } else if let Rewrite::NameFromHands(_, among) = ability.replacement()?.rewrite {
            Some(render_card_filter(*among, &Words::NONE))
        } else {
            None
        }
    })
}

/// What the filter of the resolving spell or ability that `d` carries says its candidates
/// are, for `{what}`.
fn resolved_filter_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    // The permanent another chooses as it enters: "creature you control".
    if d.prompt.purpose == Purpose::Choose
        && let Some(entering) = d.about.sole()
        && let Some(what) = chosen_as_enters_what(t, obs, entering)
    {
        return Some(what);
    }
    if d.prompt.purpose == Purpose::PutCounterOn {
        return shared_name(t, obs, d);
    }
    if d.prompt.purpose == Purpose::ChooseOfColor {
        return of_color_what(t, obs, d, resolving?);
    }
    d.filter.zip(resolving).and_then(|(ix, e)| {
        let ability = e.ability_in(t)?;
        let filter = ability.filter_at(ix)?;
        let words = obs.shown().entry_words(e);
        // Permanents: "a creature", not "a creature card".
        if matches!(d.prompt.purpose, Purpose::Sacrifice | Purpose::AttachTo) {
            render_cost_permanents(
                vellum_card::Chosen {
                    zone: Zone::Battlefield,
                    filter,
                    other: sacrifices_another(ability, filter),
                    measure: Measure::Count(u8::try_from(d.prompt.most.max(1)).unwrap_or(u8::MAX)),
                },
                &words,
            )
        } else {
            let x = Some(vellum_engine::UnsignedNumber::to_u8_saturating(e.x));
            // A look or a search that takes several names them in the plural.
            let several = matches!(
                d.prompt.purpose,
                Purpose::Look
                    | Purpose::Search
                    | Purpose::SearchDifferentNames
                    | Purpose::SearchDifferentPowers
            );
            if d.prompt.purpose == Purpose::RevealAsEnters || (several && d.prompt.most > 1) {
                Some(render_card_filter_plural(filter, &words, x))
            } else {
                Some(render_card_filter_with_x(filter, &words, x))
            }
        }
    })
}

/// Whether the ability has a player sacrifice "another" of what `filter` accepts, so that
/// its question says "another creature" and not "a creature".
fn sacrifices_another(ability: &vellum_card::Ability, filter: Filter) -> bool {
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    effect.any(&|instruction| {
        matches!(
            instruction,
            Effect::SacrificeChosen { filter: sacrificed, other: true, .. }
                if *sacrificed == filter
        )
    })
}

/// Names the subject of an exile choice at the beginning of a resolving ability.
fn exiled_counter_choice<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<String> {
    let Behavior::Data(effect) = entry.ability_in(t)?.body() else {
        return None;
    };
    let first = match effect {
        Effect::Sequence(effects) => effects.first()?,
        effect => effect,
    };
    let Effect::Choose {
        among:
            Objects::All {
                zone: Zone::Exile,
                filter:
                    Filter::All(
                        [
                            Filter::Owned(Players::EachOpponent),
                            Filter::WithCounter(Some(kind)),
                        ],
                    ),
            },
        ..
    } = first
    else {
        return None;
    };
    Some(opponents_exiled_counter_card(*kind))
}
