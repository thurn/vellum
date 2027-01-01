//! A decision's prompt as its seat is sent it ([`PromptView`]): the record the decision
//! carries ([`Prompt`]) by public slot and relative to the viewer, worded by the table.

use vellum_engine::card::{
    Measure, ModeIx, ModePicks, Part, PileSide, Place, Prompt, Purpose, Subtype, Types,
};
use vellum_engine::filter::Evaluate as _;
use vellum_engine::memos::LinkKind;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Seat, State, Zone,
};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeOption, ModeSelection, PlaceName};

mod chooser;

use chooser::{show_choices, show_counters_or_tokens, show_modes};

use super::pick::materials;
use super::wording::{
    Does, Holes, budget_words, cancel_word, counters_or_tokens, end_words, modal_target_title,
    mode_subtitle, pile_word, range_words, spree_words, tiered_words,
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
    let cost = super::wording::prompt_cost(d, counters);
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
    if d.prompt.purpose == Purpose::ChooseAttachment
        && let Some(host) = d
            .about
            .one_per_stack()
            .sole()
            .and_then(|slot| crate::protocol::name(t, obs, slot))
    {
        words.title = what.map_or_else(
            || Msg::prompt_choose_attachment_to(host),
            |what| Msg::prompt_attach_to_title(what, host),
        );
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
    // The order of the graveyard already fixes which card will pay. Name it before
    // the player accepts, including when another card covers it in the pile.
    if d.prompt.purpose == Purpose::MayPay
        && d.prompt.places == [Place::Exile, Place::None]
        && d.prompt.count == 1
        && holes.from == Some(Zone::Graveyard)
        && let Some(name) = about.and_then(|slot| crate::protocol::name(t, obs, slot))
    {
        words.title = Msg::prompt_exile_cost_whether(name);
    }
    let mut view = PromptView {
        about: slots(asked_about(obs, d)),
        about_ability: d.prompt.ability_asked_about(),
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
    super::vote_of::word(&mut view, obs, d);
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
        | Purpose::NamePosition
        | Purpose::ChooseLetter
        | Purpose::Sector => show_choices(view, t, obs, d),
        // Their `count` words the options (a result, a base size or the kind of a counter) or their
        // end: it is no number of picks, so a chooser must not lay out room for that many.
        Purpose::AdjustDie
        | Purpose::DieDirection
        | Purpose::RerollDice
        | Purpose::ExchangeDie
        | Purpose::ExchangeBaseStat => {
            show_choices(view, t, obs, d);
            view.count = None;
        }
        Purpose::IgnoreDie => {
            show_choices(view, t, obs, d);
            super::rolled_dice::word(view, obs, d);
        }
        Purpose::ChooseSticker => super::stickers::show(view, t, obs, d),
        Purpose::RerollStoredDice => super::rolled_dice::show_stored(view, t, obs, d),
        Purpose::ChoosePile | Purpose::ChooseRevealedPile | Purpose::ExiledPiles => {
            show_piles(view, t, obs, d);
        }
        Purpose::Modes => show_modes(view, t, obs, d, holes),
        Purpose::DivideDamage | Purpose::DistributeCounters => show_division(view, obs, d),
        _ => {}
    }
}

/// Say which of two places the one card `d` is about may go to: onto the battlefield or not, or
/// into the hand or the graveyard, where the two places are the two buttons.
fn word_two_places<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some(card) = d
        .about
        .one_per_stack()
        .sole()
        .and_then(|slot| obs.copiable(slot))
    else {
        return;
    };
    if d.prompt.places[1] == Place::Graveyard {
        view.title = Msg::prompt_hand_or_graveyard(card.name(t));
        view.words.yes = Msg::prompt_pile_hand();
        view.words.no = Msg::prompt_pile_graveyard();
    } else {
        view.title = Msg::prompt_may_put_onto_battlefield_title(card.name(t));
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
            if d.prompt.places == [Place::None, Place::Graveyard]
                && let (Some(slot), Some(source)) =
                    (d.about.one_per_stack().sole(), holes.source)
                && let Some(target) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_accept_damage(source, i64::from(d.prompt.count));
            view.subtitle = Msg::prompt_destroy_otherwise(target.name(t));
        }
        Purpose::May
            if matches!(
                d.prompt.places,
                [Place::Battlefield, Place::Hand] | [Place::Hand, Place::Graveyard]
            ) =>
        {
            word_two_places(view, t, obs, d);
        }
        // "You may instead create that many tokens that are copies of enchanted permanent": a
        // yes or no whose tokens reach the battlefield either way.
        Purpose::May
            if d.prompt.places == [Place::Battlefield, Place::Battlefield]
                && let Some(slot) = d.about.one_per_stack().sole()
                && let Some(copied) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_may_copy_tokens_title(copied.name(t));
            view.words.yes = Msg::prompt_may_copy_tokens_yes();
        }
        Purpose::May if super::attacked::names(&d.prompt) => super::attacked::word(view, obs, d),
        Purpose::MayPrevent | Purpose::MayTakeDamage => super::prevention::word(view, t, obs, d),
        Purpose::DamageShare => super::prevention::share(view, t, obs, d),
        Purpose::GuessCardInHand => super::named_guess::word(view, t, d),
        Purpose::ChoosePlayer => super::redistribution::word(view, obs, d),
        Purpose::OneOf => super::redistribution::word_option(view, t, obs, d),
        Purpose::Choose if let Some(title) = choice_cost_title(t, obs) => {
            view.title = title;
        }
        Purpose::Choose if super::chosen_for::word(view, t, obs, d) => {}
        Purpose::Choose if d.prompt.places == [Place::Graveyard, Place::Battlefield] => {
            view.subtitle = Msg::prompt_choose_graveyard();
        }
        Purpose::Choose if holes.what.is_none() && chooses_creature(t, obs, d) => {
            view.title = creature_title(t, obs, d);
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
                && let Some(permanent) = d
                    .about
                    .one_per_stack()
                    .sole()
                    .and_then(|slot| obs.copiable(slot)) =>
        {
            view.title = Msg::prompt_put_counters_title(kind.name(), permanent.name(t));
        }
        // "Attach {name} to a Samurai.", of the Equipment the pick before took.
        Purpose::AttachTo
            if let Some(what) = holes.what
                && let Some(slot) = d.about.one_per_stack().sole()
                && let Some(equipment) = obs.copiable(slot) =>
        {
            view.title = Msg::prompt_attach_to_title(equipment.name(t), what);
        }
        Purpose::EncodeCreature
            if let Some(card) = d
                .about
                .one_per_stack()
                .sole()
                .and_then(|slot| obs.copiable(slot)) =>
        {
            view.title = Msg::prompt_encode_creature_title(card.name(t));
        }
        Purpose::CastEncodedCopy
            if let Some(card) = d
                .about
                .one_per_stack()
                .sole()
                .and_then(|slot| obs.copiable(slot)) =>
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
    let labelled = d.prompt.labels_piles();
    if !labelled
        && let Some(player) = d.prompt.separated_permanents_of()
        && player != d.player
    {
        view.title = Msg::prompt_choose_pile_theirs(side(obs, player).label());
    }
    let up = match d.prompt.separated_permanents_of() {
        Some(player) if labelled => {
            let s = obs.shown();
            let right = s.left_right_pile(s.newest_division(), player, PileSide::Right);
            slots(crate::protocol::slots_by_id(right))
        }
        Some(player) => slots(
            separated_permanents(t, obs, d, (controller, player))
                .filter_map(|(slot, first)| (!first).then_some(slot)),
        ),
        None if exiled => slots(other_exiled_pile(obs, d)),
        None => slots(
            (obs.shown().library_cards_from_top(controller))
                .take(usize::from(d.prompt.count))
                .filter(|&slot| !d.about.contains(slot)),
        ),
    };
    // The buttons under labelled piles say the labels themselves.
    let label = |option| {
        if labelled {
            Msg::default()
        } else {
            crate::prompt::wording::pile_option(option)
        }
    };
    // Where both piles say exile only to mark them as face down, neither pile is the exile zone.
    let places = if d.prompt.exiles_a_pile() {
        [None, None]
    } else {
        d.prompt.places.map(PlaceName::of)
    };
    let pile = |option: u8, cards, face_down| Pile {
        place: places[usize::from(option)],
        label: label(option),
        cards,
        exactly: None,
        closed: true,
        face_down,
    };
    view.body = ShapeBody::Mode {
        about: view.about.clone(),
        piles: vec![
            pile(
                0,
                view.about.clone(),
                d.prompt.purpose == Purpose::ChoosePile
                    || (exiled && d.prompt.part == Part::Second),
            ),
            pile(1, up, d.prompt.exiles_a_pile()),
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
    obs.shown()
        .unstacked(other)
        .fold(Vec::new(), |mut slots, slot| {
            slots.push(slot);
            slots
        })
}

/// The permanents of `player` in the two piles that the ability `controller` controls had
/// separated: those its filter accepts, each with whether it is in the first pile.
pub(crate) fn separated_permanents<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    (controller, player): (Seat, Seat),
) -> impl Iterator<Item = (L::Slot, bool)> {
    let s = obs.shown();
    let among = (obs.resolving_ability(t))
        .and_then(|ability| ability.filter_at(d.filter?))
        .unwrap_or(vellum_card::Filter::Any);
    let words =
        (obs.stack().last()).map_or(vellum_card::Words::NONE, |entry| obs.entry_words(entry));
    let separated: Vec<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player)
        .filter(|&slot| among.matches(s, t, slot, controller, &words))
        .collect();
    (separated.into_iter()).map(|slot| (slot, d.about.contains(slot)))
}

/// The objects the prompt of `d` is about. A question asked once permanents are in piles holds
/// every first pile made ([`Prompt::piles_made`]), and its own are only those of the player whose
/// permanents it separates or chooses between: none where it does neither. A card of a shared
/// library has no controller until someone takes it, so it is in no player's pile.
fn asked_about<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> impl Iterator<Item = L::Slot> {
    let made = d.prompt.piles_made();
    let chosen = d.prompt.separated_permanents_of();
    let separates = d.prompt.purpose == Purpose::SeparateRevealed;
    crate::protocol::slots_by_id(d.about).filter(move |&slot| {
        let controller = || obs.shown().controller_or_owner(slot);
        match chosen {
            _ if made == 0 => true,
            Some(player) => controller() == Some(player),
            None => separates && controller().is_none_or(|c| made & (1 << c as u8) == 0),
        }
    })
}

/// Whether `d` offers to submit the modes chosen so far.
fn offers_pass<L: Layout>(d: &Decision<L>) -> bool {
    (0..d.len()).any(|i| {
        let index = u16::try_from(i).expect("a spell has at most eight modes");
        matches!(d.candidates.option(Choice(index)), Some(Opt::Pass))
    })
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

/// The title of a creature pick. It names Armies where every candidate is one, as when amass
/// asks a player with several to "Choose an Army creature you control"
/// ([CR 701.47a](https://yawgatog.com/resources/magic-rules/#R70147a)).
fn creature_title<L: Layout>(t: &GameTable, obs: Observation<'_, L>, d: &Decision<L>) -> Msg {
    let armies = matches!(
        &d.candidates,
        vellum_engine::Candidates::Objects(slots)
            if slots.all(|slot| obs.shown().has_subtype(t, slot, Subtype::Army))
    );
    if armies {
        Msg::prompt_choose_army()
    } else {
        Msg::prompt_choose_creature()
    }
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
    // "Create a token that's a copy of a card you exiled with cards named Caller of the Untamed",
    // chosen as X is announced.
    if let Some((action, chosen, words)) = vellum_engine::chosen_cost_being_paid(obs.shown(), t)
        && let Some(filter) = vellum_card::CostPart::Chosen(action, *chosen).exiled_cards_chosen()
    {
        let cards = vellum_card::Objects::All {
            zone: Zone::Exile,
            filter,
        };
        let what = vellum_card_text::render_choosable(cards, &words)?;
        return Some(Msg::prompt_choose_from_exile(what));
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
pub fn act_prompt(slot: Option<ObjectId>) -> PromptView {
    PromptView {
        about: slot.into_iter().collect(),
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
            piles: end_words(prompt).unwrap_or_else(|| {
                if prompt.exiles_a_pile() {
                    [Msg::default(), Msg::default()]
                } else {
                    prompt.places.map(|place| pile_word(prompt.purpose, place))
                }
            }),
        },
        count: (prompt.count > 0).then_some(prompt.count),
        about: Vec::new(),
        about_ability: None,
        about_player: None,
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
