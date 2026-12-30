//! What an open decision's prompt names: the thing targeted, paid, chosen or divided among.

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
use super::decide::announced_target;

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
pub(super) fn decision_what<L: Layout>(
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
