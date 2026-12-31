//! What the ability that asks a question does, and what it names.

use std::cell::Cell;

use vellum_card::{CounterKind, Filter, Stat, Taken};
use vellum_engine::card::{
    Ability, Behavior, CostAction, CostPart, Effect, Keywords, Measure, Purpose,
};
use vellum_engine::state::{Pending, StackEntry};
use vellum_engine::{
    Decision, DecisionKind, GameTable, Layout, Observation, Opt, StationsBy, Zone, stations_by_now,
};

use super::optional;
use crate::prompt::wording::Does;

/// [`super::DecisionView::source`].
pub(super) fn decision_source<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<L::Slot> {
    match (d.kind, d.prompt.purpose) {
        // Assignment is a state-based action. An unrelated spell may still be on the stack.
        (_, Purpose::Sector) if !d.about.is_empty() => obs
            .shown()
            .permanents_with_derived()
            .find(|(_, permanent)| permanent.keywords.contains(Keywords::SPACE_SCULPTOR))
            .map(|(slot, _)| slot),
        // The source is the land entering or the creature assigning damage.
        (_, Purpose::PayLife | Purpose::ManaColor) | (DecisionKind::DamageDivision, _) => {
            d.about.one_per_stack().sole()
        }
        (_, Purpose::Color) if matches!(obs.shown().pending(), Pending::CommanderColor { .. }) => {
            d.about.one_per_stack().sole()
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
    }
}

/// What the asker of `d` does, where that changes the words of its prompt.
pub(super) fn decision_does<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Does {
    match d.prompt.purpose {
        Purpose::Behold if vellum_engine::exiles_what_is_beheld(obs.shown(), t) => {
            Does::BeholdAndExile
        }
        Purpose::ChoosePlayer
            if !d
                .candidates
                .options()
                .any(|opt| opt == Opt::Player(d.player)) =>
        {
            Does::ChooseOpponent
        }
        Purpose::Color if matches!(obs.shown().pending(), Pending::CommanderColor { .. }) => {
            Does::ChooseCommanderColor
        }
        // The color-changing instruction uses the same “Choose a color.” heading
        // as an entering permanent (ZHtP28qXqKs 21:25.5 and 31:55.0).
        Purpose::Color
            if resolving
                .and_then(|e| e.ability_in(t))
                .is_some_and(|ability| {
                    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|step| {
                        step.modifications().iter().any(|change|
                            matches!(change, vellum_card::Modification::Chosen {
                                kind: vellum_card::ChosenKind::Color, ..
                            }))
                    }))
                })
                || d.about
                    .one_per_stack()
                    .sole()
                    .is_some_and(|slot| obs.object(slot).zone() == Zone::Stack) =>
        {
            Does::ChooseColor
        }
        Purpose::Station
            if d.object_candidates()
                .any(|slot| stations_by_now(obs.shown(), t, slot) != StationsBy::Power) =>
        {
            Does::StationNotByPower
        }
        _ if vellum_engine::choosing_emerge_sacrifice(obs.shown(), t) => Does::Emerge,
        Purpose::Sacrifice if devoured_quality(t, obs, d).is_some() => Does::DevourQuality,
        // A spell's cost measured in total power, as teamwork's is, is asked as crew's is.
        Purpose::Crew
            if (obs.shown().stack().last()).is_some_and(|entry| entry.spell().is_some()) =>
        {
            Does::CastWithPower
        }
        Purpose::TapCost if taps_any_number(obs.shown(), t) => Does::AnyNumber,
        Purpose::May if matches!(obs.shown().pending(), Pending::ExileBeforeShuffle { .. }) => {
            Does::ExileDrafted
        }
        Purpose::May => resolving
            .and_then(|entry| optional::does(entry.ability_in(t)?))
            .unwrap_or_else(|| asker_does(t, resolving)),
        Purpose::Choose
            if resolving
                .and_then(|entry| entry.ability_in(t))
                .is_some_and(optional::copies_chosen) =>
        {
            Does::CopyChosen
        }
        _ => asker_does(t, resolving),
    }
}

/// The limit on the total of the cards the resolving look may take.
pub(crate) struct LookTotal {
    pub(crate) filter: Filter,
    pub(crate) stat: Stat,
    pub(crate) total: i64,
    /// A total read in the game beside a count of its own, not a printed one for any number.
    counted: bool,
}

/// The limit of the resolving look. Only the chosen modes can ask this question.
/// The tray and its instruction use the same limit even when only one card still fits.
pub(crate) fn look_total<L: Layout>(
    t: &GameTable,
    state: &vellum_engine::State<L>,
    d: &Decision<L>,
    entry: &StackEntry<L>,
) -> Option<LookTotal> {
    let ability = entry.ability_in(t)?;
    let filter = d
        .filter
        .and_then(|ix| ability.filter_at(ix))
        .unwrap_or(Filter::Any);
    let budget = |effect: &Effect| {
        let found = Cell::new(None);
        effect.any(&|instruction| {
            match instruction {
                Effect::Dig {
                    take: Taken::ChooseTotal(choice),
                    ..
                } if choice.filter == filter => found.set(Some(LookTotal {
                    filter,
                    stat: choice.stat,
                    total: i64::from(choice.total),
                    counted: false,
                })),
                // The rules tell the budget they read in the prompt.
                Effect::Dig {
                    take: Taken::ChooseRevealedTotal { choice, .. },
                    ..
                } if choice.filter == filter => found.set(Some(LookTotal {
                    filter,
                    stat: Stat::ManaValue,
                    total: i64::from(d.prompt.cost.generic),
                    counted: true,
                })),
                _ => {}
            }
            let done = found.take();
            let is_found = done.is_some();
            found.set(done);
            is_found
        });
        found.take()
    };
    if let Some(modal) = ability.modes() {
        let modes = modal.chosen(state.entry_modes(entry));
        modal
            .shared
            .into_iter()
            .chain(modes.map(|mode| mode.effect))
            .find_map(budget)
    } else {
        ability.data_effects().find_map(budget)
    }
}

/// The number of eligible cards is not a promise that they all fit. Name the total
/// the player may spend and the cards that count toward it.
pub(super) fn word_look_total<L: Layout>(
    prompt: &mut crate::prompt::PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) {
    if d.prompt.purpose == Purpose::Look
        && d.kind == DecisionKind::ChooseUpTo
        && d.prompt.places[0] == vellum_engine::card::Place::Battlefield
        && let Some(entry) = resolving
        && let Some(choice) = look_total(t, obs.shown(), d, entry)
    {
        let words = obs.shown().entry_words(entry);
        let x = vellum_engine::UnsignedNumber::to_u8_saturating(entry.x);
        let cards = vellum_card_text::render_card_filter_plural(choice.filter, &words, Some(x));
        let what = format!(
            "{cards} with total {} {} or less",
            choice.stat.name(),
            choice.total
        );
        if choice.counted {
            let most = i64::from(d.prompt.most);
            prompt.subtitle = vellum_messages::Msg::prompt_look_battlefield_up_to(what, most);
        } else {
            prompt.title = vellum_messages::Msg::prompt_choose_any_number();
            prompt.subtitle = vellum_messages::Msg::prompt_look_battlefield_any(what);
        }
        prompt.words.decline = crate::prompt::wording::counted(&prompt.words.confirm, 0, 0);
    }
}

/// The kind of counters that the resolving ability offers its cast for, as many as the spell's mana
/// value ([`vellum_card::CastTerms::counters_for_mana_value`]), if it makes such an offer.
pub(super) fn cast_offered_for<L: Layout>(
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
) -> Option<CounterKind> {
    let Behavior::Data(effect) = resolving?.ability_in(t)?.body() else {
        return None;
    };
    let kind = Cell::new(None);
    effect.any(&|instruction| {
        if let Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } = instruction {
            kind.set(terms.counters_for_mana_value);
        }
        kind.get().is_some()
    });
    kind.get()
}

/// What the resolving ability that asks does, for the prompts Arena words after it.
fn asker_does<L: Layout>(t: &GameTable, resolving: Option<&StackEntry<L>>) -> Does {
    let Some(ability) = resolving.and_then(|e| e.ability_in(t)) else {
        return Does::Nothing;
    };
    if ability.connives() {
        Does::Connive
    } else if ability.recruits() {
        Does::Recruit
    } else if ability.is_modular_dies() {
        Does::Modular
    } else if ability.plays_a_card() {
        Does::PlayCard
    } else if ability.discovers() {
        Does::Discover
    } else if ability.is_siege() {
        Does::Siege
    } else if ability.exiles_several_face_down() {
        Does::ExileFaceDown
    } else if let Some(way) = ability.looks_and_turns_face_down() {
        Does::TurnFaceDown(way)
    } else if ability.any_number_of().is_some() {
        Does::AnyNumber
    } else if ability.may_transform() {
        Does::Transform
    } else if let Some(cards) = discards_several(ability) {
        Does::DiscardSeveral(cards)
    } else {
        Does::Nothing
    }
}

/// How many cards the discard of an "unless" of `ability` takes, where it is an alternative to
/// another cost and takes several.
fn discards_several(ability: &Ability) -> Option<u8> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let cards = Cell::new(None);
    effect.any(&|instruction| {
        if let Effect::Unless { cost, .. } = instruction
            && let [CostPart::OneOf(alternatives)] = cost.parts()
        {
            for alternative in *alternatives {
                if let [CostPart::Chosen(CostAction::Discard, chosen)] = alternative.parts()
                    && let Measure::Count(n @ 2..) = chosen.measure
                {
                    cards.set(Some(n));
                }
            }
        }
        cards.get().is_some()
    });
    cards.get()
}

/// What "any number of" the resolving ability asks for, in the plural: "other creatures",
/// "Equipment", "Sagas". Or what a spell's caster gives up any number of for a lower cost, but for
/// a sacrifice, whose words come from its count: "white cards from your hand".
pub(super) fn any_number_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    // "Unless you remove a counter from a permanent you control": it pays no cost, so no cost
    // being paid says it.
    if d.prompt.purpose == Purpose::RemoveCountersAmong
        && d.prompt.count == 1
        && let Some(entry) = resolving
        && let Some(ability) = entry.ability_in(t)
        && let Some(what) =
            vellum_card_text::render_unless_counter(ability, &obs.shown().entry_words(entry))
    {
        return Some(what);
    }
    if let Some((given, words)) = vellum_engine::giving_up_any_number(obs.shown(), t) {
        return vellum_card_text::render_given_up(given, &words);
    }
    if d.prompt.discards_any_number() {
        return entering_discard(t, obs, d);
    }
    if let Some(what) = devoured_quality(t, obs, d) {
        return Some(what);
    }
    // The entering permanent's own words say what loses its counters.
    if d.prompt.removes_all_counters() {
        let slot = d.about.one_per_stack().sole()?;
        let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
        return vellum_card_text::render_entry_nouns(face);
    }
    let any_number = d.kind == DecisionKind::ChooseUpTo
        && matches!(
            d.prompt.purpose,
            Purpose::Sacrifice | Purpose::AttachEach | Purpose::RemoveCounterEach
        );
    let entry = resolving.filter(|_| any_number)?;
    vellum_card_text::render_any_number(entry.ability_in(t)?, &obs.shown().entry_words(entry))
}

/// The permanents of a quality that the permanent `d` is about devours as it enters, "Foods".
/// `None` for another question, and for a permanent that enters as a copy, whose own face doesn't
/// say.
fn devoured_quality<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    if d.prompt.purpose != Purpose::Sacrifice || d.kind != DecisionKind::ChooseUpTo {
        return None;
    }
    let slot = d.about.one_per_stack().sole()?;
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    vellum_card_text::render_entry_nouns(face)
}

/// The cards that the permanent `d` is about discards any number of as it enters, "creature cards"
/// ([`vellum_card::EntryAction::DiscardForCounters`]). `None` for another question, and for a permanent that
/// enters as a copy, whose own face doesn't say.
fn entering_discard<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    if !d.prompt.discards_any_number() {
        return None;
    }
    let slot = d.about.one_per_stack().sole()?;
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    vellum_card_text::render_discarded_as_enters(face)
}

/// What champion's question names, "a Goblin or Shaman". It pays no cost, so no cost being paid
/// says it.
pub(super) fn championed_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    let entry = resolving.filter(|_| d.prompt.purpose == Purpose::ExileCost)?;
    let quality = entry.ability_in(t)?.championed()?;
    Some(vellum_card_text::render_beheld(
        quality,
        &obs.shown().entry_words(entry),
    ))
}

/// The face whose ability on top of the stack is choosing its targets; `None` for a spell. The
/// prompt's words call an ability's own source by it, as "this creature".
pub(crate) fn targeting_face<'t, L: Layout>(
    t: &'t GameTable,
    obs: Observation<'_, L>,
) -> Option<&'t vellum_card::Face> {
    let entry = obs.stack().last()?;
    (entry.spell().is_none()).then(|| t.def(entry.card()).face(entry.face()))
}

/// What a pick of several targets names, with its limit: "up to two creatures you control".
pub(super) fn several_targets_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    let entry = obs.stack().last()?;
    let (mut spec, words) = super::decide::pending_target_spec(t, obs.shown(), entry)?;
    // "Other creatures" excludes the source, not the creature an Aura enchants.
    // Only say "other" when the source itself has the requested type.
    if spec.other
        && let Filter::Types(types) = spec.filter
    {
        spec.other = entry.source().is_some_and(|source| {
            obs.shown().is_current(source) && obs.shown().types(t, source.slot).intersects(types)
        });
    }
    // "Divided as you choose among any number of targets" has its total as the spec's count,
    // which is no limit the card prints.
    if let Pending::Casting(casting) = obs.shown().pending()
        && vellum_engine::divides_among(obs.shown(), t, entry, casting.spec)
    {
        spec.count = u8::MAX;
    }
    let most = u8::try_from(d.prompt.most).unwrap_or(u8::MAX);
    Some(vellum_card_text::render_divided_recipients(
        spec, most, &words, false,
    ))
}

/// Whether the cost being paid taps any number of permanents
/// ([`vellum_card::CostPart::tap_any_number`]), or X of them for a mana ability whose X is how many
/// its controller picks. An X announced first is asked for as [`Purpose::TapX`] instead.
pub(crate) fn taps_any_number<L: Layout>(s: &vellum_engine::State<L>, t: &GameTable) -> bool {
    vellum_engine::chosen_cost_being_paid(s, t).is_some_and(|(action, chosen, _)| {
        action == CostAction::Tap
            && matches!(chosen.measure, Measure::AtLeast(_) | Measure::ExactlyX)
    })
}

/// The permanent an activation taps, the X permanents a tap cost asks for, or the kind of which a
/// spell's cost taps any number, or the
/// creatures that must share a creature type.
pub(super) fn tap_cost_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<String> {
    let (CostAction::Tap, chosen, words) = vellum_engine::chosen_cost_being_paid(obs.shown(), t)?
    else {
        return None;
    };
    let n = match chosen.measure {
        Measure::SharedCreatureType(_) => {
            let left = u8::try_from(d.prompt.most).unwrap_or(u8::MAX);
            return Some(vellum_card_text::render_tapped_sharing_a_type(
                chosen.filter,
                left,
                &words,
            ));
        }
        Measure::Count(1) => 1,
        Measure::ExactlyX if d.prompt.purpose == Purpose::TapX => {
            u8::try_from(d.prompt.count).unwrap_or(u8::MAX)
        }
        Measure::AtLeast(_) | Measure::ExactlyX => {
            let tapped = vellum_card::AnyNumber {
                action: CostAction::Tap,
                zone: chosen.zone,
                filter: chosen.filter,
                less: 0,
            };
            return vellum_card_text::render_given_up(tapped, &words);
        }
        _ => return None,
    };
    Some(vellum_card_text::render_tapped_permanents(
        chosen.filter,
        n,
        &words,
    ))
}

/// The name of the permanent whose ability is being paid for with a card exiled with it
/// ([`CostAction::PutExiledWithThis`]). None for the cards opponents own that another cost takes.
pub(super) fn exiled_with_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
) -> Option<String> {
    let s = obs.shown();
    let (CostAction::PutExiledWithThis, ..) = vellum_engine::chosen_cost_being_paid(s, t)? else {
        return None;
    };
    let source = s.stack().last()?.source()?;
    s.names_of(t, source.slot).own().next().map(str::to_owned)
}
