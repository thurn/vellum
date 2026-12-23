//! Building the open decision, its refusals and what passing leads to.

use vellum_card::render::{
    opponents_exiled_counter_card, render_card_filter, render_card_filter_plural,
    render_card_filter_with_x, render_cast_choice, render_cost_permanents, render_counters_among,
    render_created_tokens, render_divided_recipients, render_optional_card_filter,
    render_optional_target_subject,
};
use vellum_card::{Behavior, Effect, Filter, Objects, Rewrite, Words};
use vellum_engine::card::{CostAction, Measure, Part, Players, Purpose, TargetKind};
use vellum_engine::layout::Queue;
use vellum_engine::state::{CastStep, Pending, StackEntry, TurnStep};
use vellum_engine::{
    Candidates, Decision, DecisionKind, GameTable, Layout, NextStop, Observation, Opt, Refusal,
    SlotId, Zone, ZoneKey, attack_refusal, can_declare_blockers, next_step_stop, next_stop,
    refusal,
};
use vellum_messages::Msg;

use super::ObjectId;
use super::{
    Candidate, CandidateView, CastingName, DecisionId, DecisionView, Kind, PassTo, RefusalView,
    Refused, StackItem, StopsSetting, candidate, card_label, catalog_label, name, shown, side,
    stack_item,
};
use crate::prompt::wording::Does;
use crate::prompt::{halt_prompt, prompt_view};

fn decision_candidates<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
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
            let mut candidates: Vec<_> = d
                .candidates
                .options()
                .map(|o| {
                    let mut view = candidate(t, obs, o);
                    if let Some(label) = catalog_label(t, obs, d, o) {
                        view.label = Msg::literal(label);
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
    let mut candidates = decision_candidates(t, obs, d);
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
    // What the asker's filter says its candidates are, for the prompt to name them.
    let what = decision_what(t, obs, d, resolving);
    let does = if d.prompt.purpose == Purpose::ChoosePlayer
        && !d
            .candidates
            .options()
            .any(|opt| opt == Opt::Player(d.player))
    {
        Does::ChooseOpponent
    } else if d.prompt.purpose == Purpose::Color
        && d.about
            .sole()
            .is_some_and(|slot| obs.object(slot).zone() == Zone::Stack)
    {
        Does::ColorAsEnters
    } else if vellum_engine::choosing_emerge_sacrifice(obs.shown()) {
        Does::Emerge
    } else {
        asker_does(t, resolving)
    };
    let mut prompt = prompt_view(t, obs, d, asker, what.as_deref(), does);
    // An offer to cast asks in the words of the sentence that makes it, as "Cast the exiled
    // card without paying its mana cost?" (`_R14oAqrau4 30:05.0`).
    if d.prompt.purpose == Purpose::CastOffer
        && !matches!(does, Does::PlayCard | Does::Siege)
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
        source: decision_source(obs, d, resolving),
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
/// from casts of that face that do not pay it.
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
    if alternatives.is_empty() {
        return;
    }
    for (candidate, option) in candidates.iter_mut().zip(options) {
        if let Opt::Cast { slot, face, costs } = *option
            && alternatives.contains(&(ObjectId::of(slot), face.get()))
            && let Some(card) = obs.card(slot)
        {
            candidate.text = render_cast_choice(t.def(card), face, costs, &obs.words_of(slot));
        }
    }
}

/// The cards in the viewer's hand they may neither cast nor play as a land at their priority
/// ([`DecisionView::refused`]).
pub(super) fn refused<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Vec<Refused> {
    crate::protocol::slots_by_id(obs.zone(ZoneKey::Of(obs.viewer(), Zone::Hand)))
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

/// [`DecisionView::source`].
fn decision_source<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<ObjectId> {
    let slot = match (d.kind, d.prompt.purpose) {
        // The source is the land entering or the creature assigning damage.
        (_, Purpose::PayLife | Purpose::ManaColor) | (DecisionKind::DamageDivision, _) => {
            d.about.sole()
        }
        (
            DecisionKind::Priority
            | DecisionKind::Attacker
            | DecisionKind::AttackTarget
            | DecisionKind::Blocker
            | DecisionKind::BlockTarget,
            _,
        ) => None,
        _ => resolving
            .or_else(|| obs.stack().last())
            .and_then(vellum_engine::state::StackEntry::object)
            .map(|r| r.slot),
    };
    slot.map(|slot| ObjectId(slot.num()))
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
        CastStep::Divide { place, .. } => entry.targets.as_slice().get(place.index())?.spec(),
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
        (false, true) => render_optional_target_subject(spec, &words),
        (false, false) => vellum_card::render::render_target_subject(spec, &words),
    }
}

/// What a cost being paid says the objects it takes are: "two creatures", "a blue card".
fn paid_what(
    prompt: vellum_card::Prompt,
    action: CostAction,
    chosen: &vellum_card::Chosen,
    words: &vellum_card::Words,
) -> Option<String> {
    // What is left to pay with, of the number the cost takes.
    let left = vellum_card::Chosen {
        measure: Measure::Count(u8::try_from(prompt.most).unwrap_or(u8::MAX)),
        ..*chosen
    };
    match (prompt.purpose, action) {
        (Purpose::ReturnToHandCost, CostAction::ReturnToHand) => {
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
        (Purpose::Sacrifice, CostAction::Sacrifice) => render_cost_permanents(left, words),
        (Purpose::RemoveCountersAmong, CostAction::RemoveCounter(Some(kind))) => {
            render_counters_among(kind, left, words)
        }
        // "Exile a creature you control.": permanents, as the cost's own text names them.
        (Purpose::ExileCost | Purpose::ExileOtherCost, CostAction::Exile)
            if chosen.zone == Zone::Battlefield =>
        {
            render_cost_permanents(left, words)
        }
        // Retrace's "Discard a land card." (Arena, `IEXcjBn3BXk 32:07.5`) names its cards
        // as an exile cost does.
        (Purpose::Discard, CostAction::Discard)
        | (Purpose::ExileCost | Purpose::ExileOtherCost, CostAction::Exile) => {
            Some(render_card_filter(chosen.filter, words))
        }
        _ => None,
    }
}

/// What a pick of several targets names, with its limit: "up to two creatures you control".
fn several_targets_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    let (mut spec, words) = announced_target(t, obs)?;
    // "Divided as you choose among any number of targets" has its total as the spec's count,
    // which is no limit the card prints.
    if let Pending::Casting(casting) = obs.shown().pending()
        && let Some(entry) = obs.stack().last()
        && vellum_engine::divides_among(obs.shown(), t, entry, casting.spec)
    {
        spec.count = u8::MAX;
    }
    let most = u8::try_from(d.prompt.most).unwrap_or(u8::MAX);
    Some(render_divided_recipients(spec, most, &words, false))
}

/// What the asker's filter or target spec says a prompt's candidates are, for `{what}`.
fn decision_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    if matches!(
        d.prompt.purpose,
        Purpose::ReturnToHandCost
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::Sacrifice
            | Purpose::RemoveCountersAmong
            | Purpose::Discard
    ) {
        let paying = vellum_engine::chosen_cost_being_paid(obs.shown(), t);
        // A sacrifice asked as an ability resolves ("you may sacrifice a creature") pays no
        // cost: the filter the decision carries names its permanents, below.
        if paying.is_none() && d.prompt.purpose == Purpose::Sacrifice {
            return resolved_filter_what(t, obs, d, resolving);
        }
        // A discard that no cost asks falls through to the questions below.
        if paying.is_some() || d.prompt.purpose != Purpose::Discard {
            return paying
                .and_then(|(action, chosen, words)| paid_what(d.prompt, action, chosen, &words));
        }
    }
    if d.prompt.purpose == Purpose::TapX {
        let n = u8::try_from(d.prompt.count).unwrap_or(u8::MAX);
        return vellum_engine::chosen_cost_being_paid(obs.shown(), t).map(|(_, chosen, words)| {
            vellum_card::render::render_tapped_permanents(chosen.filter, n, &words)
        });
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
    // The permanent an optional effect would damage, by name.
    if d.prompt.purpose == Purpose::MayDamage {
        return name(t, obs, d.about.sole()?).map(str::to_owned);
    }
    if d.prompt.purpose == Purpose::May {
        return optional_token_words(t, obs, resolving?);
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
        return Some(vellum_card::render::render_tapped_permanents(
            filter, n, &words,
        ));
    }
    // A choice from exile can name a filter over the entire zone, rather than filtering
    // one player's pile. In that case the decision carries no filter index.
    if d.prompt.purpose == Purpose::Choose
        && shown(d).is_some_and(|slot| obs.object(slot).zone() == Zone::Exile)
        && let Some(subject) = resolving.and_then(|entry| exiled_counter_choice(t, entry))
    {
        return Some(subject);
    }
    resolved_filter_what(t, obs, d, resolving)
}

/// What the permanent entering from `slot` may enter as a copy of: "a creature card".
fn entering_copy_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    face.abilities.iter().find_map(|ability| {
        if let Rewrite::EnterAsCopy { of, .. } = ability.replacement()?.rewrite {
            Some(render_card_filter(*of, &Words::NONE))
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
    d.filter.zip(resolving).and_then(|(ix, e)| {
        let ability = e.ability_in(t)?;
        let filter = ability.filter_at(ix)?;
        let words = obs.shown().entry_words(e);
        if d.prompt.purpose == Purpose::Sacrifice {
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
                Purpose::Look | Purpose::Search | Purpose::SearchDifferentNames
            );
            if several && d.prompt.most > 1 {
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

/// How the optional token creation names its tokens.
fn optional_token_words<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    entry: &StackEntry<L>,
) -> Option<String> {
    let Effect::CreateTokens {
        token,
        count,
        arrival,
        ..
    } = *optional_token_creation(entry.ability_in(t)?)?
    else {
        return None;
    };
    Some(render_created_tokens(
        token,
        count,
        arrival,
        &obs.shown().entry_words(entry),
    ))
}

/// A token creation whose optional question is unambiguous in this ability.
fn optional_token_creation(ability: &vellum_card::Ability) -> Option<&'static Effect> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let effects = match effect {
        Effect::Sequence(effects) => *effects,
        effect => std::slice::from_ref(effect),
    };
    let mut optional = None;
    for effect in effects {
        if let Effect::May { effect, .. } = *effect
            && matches!(effect, Effect::CreateTokens { .. })
            && optional.is_none()
        {
            optional = Some(effect);
        } else if effect.any(&|e| matches!(e, Effect::May { .. })) {
            return None;
        }
    }
    optional
}

/// What the resolving ability that asks does, for the prompts Arena words after it.
fn asker_does<L: Layout>(t: &GameTable, resolving: Option<&StackEntry<L>>) -> Does {
    let Some(ability) = resolving.and_then(|e| e.ability_in(t)) else {
        return Does::Nothing;
    };
    if ability.connives() {
        Does::Connive
    } else if ability.is_modular_dies() {
        Does::Modular
    } else if ability.plays_a_card() {
        Does::PlayCard
    } else if ability.is_siege() {
        Does::Siege
    } else if ability.exiles_several_face_down() {
        Does::ExileFaceDown
    } else {
        Does::Nothing
    }
}
