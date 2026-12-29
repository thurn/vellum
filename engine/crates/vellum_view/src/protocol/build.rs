//! Building a [`PlayerView`] from one player's [`Observation`].

use vellum_card::Limit;
use vellum_card::definition::Shape;
use vellum_engine::card::{
    Ability, AbilityKind, CastingKind, FaceIx, Keywords, Part, Purpose, Types,
};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::event::{Event, LossCause};
use vellum_engine::layout::Queue;
use vellum_engine::state::{CounterKind, Memo, ObjectMarks, ObjectRef, Pending, StackEntry};
use vellum_engine::table::Capability;
use vellum_engine::{
    Choice, Decision, GameTable, Layout, Observation, Opt, Outcome, Seat, SlotId, Small, State,
    Zone, ZoneKey,
};

use super::{
    CardType, DecisionId, DesignationView, DoorsView, Facing, Keyword, ObjectId, ObjectRecord,
    ObjectView, PlayerView, Players, SHARED_PILE_SIDE, SharedPiles, Side, StackItem, Status,
    StopsSetting, TurnView, ZoneName, decision_view, game_events, halt_view, outcome_view,
    own_number, stack_item,
};

mod ability_changes;
mod damage;
mod drawn;
mod marks;
mod objects;
pub(super) mod players;

mod chosen_outside;
use drawn::Drawing;
pub use drawn::Drawn;
use marks::finish_objects;

use objects::{
    class_bars, combat_view, cost_to_cast, counter_views, designations, doors, face_down_ward,
    saga_chapters,
};
use players::{companion_payer, player_state, settlement};
pub use players::{side, side_in};

/// The public face of a spell that may leave the stack before the next view.
/// [CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a) asks for
/// "a 2/2 face-down creature with no text, no name, no subtypes, and no mana cost".
pub(super) fn face_down_spell(slot: ObjectId, controller: Side, face: FaceIx) -> ObjectView {
    let mut spell = ObjectView::hidden(slot, ZoneName::Stack, controller, controller);
    spell.facing = Facing::Down;
    spell.types.push(CardType::Creature);
    let body = vellum_engine::card::FACE_DOWN_COPY.face(face);
    spell.pt = body
        .power
        .zip(body.toughness)
        .map(|(power, toughness)| super::PowerToughness {
            power: i64::from(power),
            toughness: i64::from(toughness),
        });
    spell.ward = objects::spell_ward(face);
    spell
}

/// Where the game stands, as the session knows it: what [`player_view`] turns into a [`Status`].
#[derive(Clone, Copy, Debug)]
pub enum Moment<'a, L: Layout = Small> {
    /// The viewer's decision `id` is open, asked by the resolution of the stack entry given,
    /// if one asks it.
    Deciding(DecisionId, &'a Decision<L>, Option<&'a StackEntry<L>>),
    /// The viewer is halted ([`DecisionView::halt`](super::DecisionView::halt)) with decision `id`.
    Halted(DecisionId),
    /// An AI is deciding, possibly during the resolution of a stack entry.
    Thinking {
        resolving: Option<&'a StackEntry<L>>,
        decision: Option<&'a Decision<L>>,
    },
    /// Another human is deciding or has stopped at a step without a rules decision.
    WaitingForHuman {
        resolving: Option<&'a StackEntry<L>>,
        decision: Option<&'a Decision<L>>,
    },
    Playing,
    Stopped,
    /// The game is over; `cause`, why the loser lost, when the session saw it
    /// ([`Event::Lose`]), and `hurt_by`, the source of the damage that last lowered their
    /// life, if damage rather than a loss of life did.
    Over {
        outcome: Outcome,
        cause: Option<LossCause<L>>,
        hurt_by: Option<ObjectRef<L>>,
    },
}

/// The status of the view: the viewer's decision, or what the game is doing instead.
fn status_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    moment: Moment<'_, L>,
    stops: StopsSetting,
) -> Status {
    match moment {
        Moment::Deciding(id, d, resolving) => {
            debug_assert_eq!(
                d.decider,
                obs.viewer(),
                "a view shows only its viewer's decision"
            );
            Status::Deciding {
                decision: decision_view(t, obs, id, d, resolving, stops),
            }
        }
        Moment::Halted(id) => Status::Deciding {
            decision: halt_view(t, obs, id, stops),
        },
        Moment::Thinking { .. } => Status::Thinking,
        Moment::WaitingForHuman { .. } => Status::WaitingForHuman,
        Moment::Playing => Status::Playing,
        Moment::Stopped => Status::Stopped,
        Moment::Over { .. } => Status::Over {
            outcome: outcome_view(t, obs, moment),
        },
    }
}

/// Builds the viewer's view of `obs`'s position (the position the open decision is made in,
/// `vellum_engine::view`) at `moment`, with `events`, the engine's events since the previous view.
/// Everything in it, events included, comes through `obs`.
pub fn player_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    moment: Moment<'_, L>,
    stops: StopsSetting,
    events: &[Event<L>],
) -> PlayerView {
    player_view_said(t, obs, moment, stops, events, &[])
}

/// [`player_view`] with `said`, what the engine said of each of `events` as they happened
/// ([`crate::script::Names::follow`]). An ability's text reads through the text changes its
/// event's tag kept, which the state forgets once the stack is empty, so an ability that
/// triggered and resolved since the previous view still says the words it read then.
pub fn player_view_said<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    moment: Moment<'_, L>,
    stops: StopsSetting,
    events: &[Event<L>],
    said: &[crate::script::Said],
) -> PlayerView {
    player_view_after(t, obs, moment, stops, events, said, None)
}

/// [`player_view_said`], equal to it in everything, drawn faster from `before`, the objects of
/// the same viewer's latest view of the same game: those that nothing has changed since are
/// kept from it ([`Drawn`]).
pub fn player_view_after<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    moment: Moment<'_, L>,
    stops: StopsSetting,
    events: &[Event<L>],
    said: &[crate::script::Said],
    before: Option<&Drawn<L>>,
) -> PlayerView {
    let turn = obs.turn();
    let drawing = Drawing::new(t, obs, before);
    let mut objects = outside_the_game(&drawing, moment);
    let piles =
        |objects: &mut Vec<ObjectView>, lists: [&[ObjectId]; 3]| {
            objects.extend(lists.into_iter().flatten().map(|&slot| {
                drawing.object(L::Slot::from_num(slot.0).expect("a slot of the game"))
            }));
        };
    // A shared library and graveyard are sent once, as no player's
    // ([`PlayerView::shared`]).
    let shared = obs.shown().shares_zones().then(|| SharedPiles {
        library: slots(obs.library(obs.viewer()).iter().copied()),
        graveyard: slots(obs.graveyard(obs.viewer()).iter().copied()),
    });
    if let Some(shared) = &shared {
        piles(&mut objects, [&shared.library, &shared.graveyard, &[]]);
    }
    let payer = companion_payer(moment);
    let mut player_state = |p: Seat| {
        let state = player_state(t, obs, p, payer == Some(p));
        // The command zone is a public zone (CR 400.2): "Graveyard, battlefield, stack, exile,
        // ante, and command are public zones." Its cards are objects of every view, in the
        // order of the player's `command` list, which the script table keeps too.
        let lists = [&state.library[..], &state.graveyard, &state.command];
        piles(&mut objects, lists);
        unordered_zones(&drawing, p, &mut objects);
        state
    };
    // Every seated player, those who left included, by side: the viewer, then each other
    // player in turn order after them.
    let viewer = obs.viewer();
    let shown = obs.shown();
    let players = Players {
        seats: shown
            .players_in_turn_order_from(viewer, shown.seated())
            .map(&mut player_state)
            .collect(),
    };
    let phased_out = add_battlefield_objects(&drawing, &mut objects);
    let mut stack: Vec<_> = obs.stack().iter().map(|e| stack_item(t, obs, e)).collect();
    objects.extend(
        obs.stack()
            .iter()
            .filter_map(StackEntry::spell)
            .map(|r| drawing.object(r.slot)),
    );
    // A resolving spell's card stays on the stack until its resolution ends
    // ([CR 608.2n](https://yawgatog.com/resources/magic-rules/#R6082n): "As the final part of
    // an instant or sorcery spell's resolution, the spell is put into its owner's
    // graveyard").
    let (resolving, waiting) = match moment {
        Moment::Deciding(_, _, entry) => (entry, None),
        Moment::Thinking {
            resolving,
            decision,
        }
        | Moment::WaitingForHuman {
            resolving,
            decision,
        } => (resolving, decision.filter(|d| d.decider != viewer)),
        _ => (None, None),
    };
    if let Some(entry) = resolving
        && let Some(r) = entry.spell()
        && obs.object(r.slot).zone() == Zone::Stack
    {
        objects.push(drawing.object(r.slot));
    }
    // While the other player answers a question of its resolution, the entry stays on top of
    // the viewer's stack: the viewer's own questions name it apart ([`DecisionView::resolving`]).
    if let Some(entry) = resolving
        && !matches!(moment, Moment::Deciding(..))
    {
        stack.push(stack_item(t, obs, entry));
    }
    finish_objects(t, obs, &mut objects);
    PlayerView {
        damage_effects: damage::waiting(t, obs),
        match_view: None,
        places: None,
        settlement: settlement(t, obs),
        status: status_view(t, obs, moment, stops),
        waiting_for: waiting.map(|d| side(obs, d.decider)),
        handling: waiting.and_then(|d| super::handling::card_handling(obs, d)),
        shared,
        pending_attackers: pending_attackers(moment),
        day_night: day_night(obs.shown().day_night()),
        turn: TurnView {
            number: turn.number(),
            own_number: own_number(turn.number()),
            active: side(obs, turn.active()),
            step: turn.step().into(),
            priority: Some(side(obs, turn.priority())),
            starting: obs.starting_player().map(|p| side(obs, p)),
            flip_winner: None,
            controlled_by: turn.controller().map(|p| side(obs, p)),
            next_active: Some(side(obs, vellum_engine::next_turn_player(obs.shown(), t))),
        },
        players,
        battlefield: slots(obs.battlefield().iter().chain(&phased_out).copied()),
        objects,
        stack,
        stops,
        events: game_events(t, obs, events, said),
        undone: false,
        script: None,
    }
}

/// The objects of the view that no list of a zone holds: a copy the viewer is asked to cast
/// ([`offered_copy`]), the emblems they are asked to choose among ([`offered_emblems`]) and the
/// cards they may play from outside the game ([`playable_from_outside`]), with the revealed cards
/// outside the game that they are asked to choose among ([`chosen_outside`]).
fn outside_the_game<L: Layout>(drawing: &Drawing<'_, L>, moment: Moment<'_, L>) -> Vec<ObjectView> {
    let mut objects = offered_copy(drawing, moment);
    objects.extend(offered_emblems(drawing, moment));
    objects.extend(playable_from_outside(drawing));
    let held: Vec<_> = objects.iter().map(|object| object.slot).collect();
    objects.extend(chosen_outside::chosen_outside(drawing, moment, &held));
    objects
}

/// The cards the viewer may play from outside the game now, which the table shows beside their hand.
/// No opponent is shown those that another player may play.
fn playable_from_outside<L: Layout>(drawing: &Drawing<'_, L>) -> Vec<ObjectView> {
    let Drawing { t, obs, .. } = *drawing;
    if !t.can(Capability::OffersSideboard) {
        return Vec::new();
    }
    let offered = slots_by_id(obs.shown().offered_sideboard(obs.viewer()));
    offered.map(|slot| drawing.object(slot)).collect()
}

/// The objects of `p` in the zones with no order, which say themselves where they are.
fn unordered_zones<L: Layout>(drawing: &Drawing<'_, L>, p: Seat, objects: &mut Vec<ObjectView>) {
    let obs = drawing.obs;
    for slots in [Zone::Hand, Zone::Exile].map(|zone| obs.zone(ZoneKey::Of(p, zone))) {
        let slots = slots_by_id(slots);
        objects.extend(slots.map(|slot| drawing.object(slot)));
    }
    // The one ante zone is shared, and each card in it keeps its own owner (CR 400.1).
    let anted = slots_by_id(obs.ante_zone()).filter(|&slot| obs.object(slot).owner() == Some(p));
    objects.extend(anted.map(|slot| drawing.object(slot)));
}

/// The copy an open offer asks the viewer to cast, if it was made outside the game (see CR
/// 707.13): it is in no zone, so no list of a zone holds it, and the prompt holds it up.
fn offered_copy<L: Layout>(drawing: &Drawing<'_, L>, moment: Moment<'_, L>) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    if d.prompt.purpose != Purpose::CastOffer {
        return Vec::new();
    }
    let outside = slots_by_id(d.about).filter(|&slot| {
        let object = drawing.obs.object(slot);
        object.zone() == Zone::Nowhere && object.is_token()
    });
    outside.map(|slot| drawing.object(slot)).collect()
}

/// The emblems that the open question offers the viewer, as the choice of which effect changes
/// damage first does (see CR 616.1). An emblem is otherwise no object the view shows, only a name
/// among its player's emblems, and the prompt needs its card to hold it up in the tray. It is drawn in
/// no zone, as an offered copy is, since a player's command zone lists cards that lie on the table
/// and the script moves.
fn offered_emblems<L: Layout>(drawing: &Drawing<'_, L>, moment: Moment<'_, L>) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    let emblems = drawing.obs.shown().emblem_slots();
    if emblems.is_empty() {
        return Vec::new();
    }
    let options = (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
    let offered = options.filter_map(|option| match option {
        Opt::Object(slot) if emblems.contains(slot) => Some(slot),
        _ => None,
    });
    offered
        .map(|slot| {
            let mut emblem = drawing.object(slot);
            emblem.zone = ZoneName::Nowhere;
            emblem
        })
        .collect()
}

fn add_battlefield_objects<L: Layout>(
    drawing: &Drawing<'_, L>,
    objects: &mut Vec<ObjectView>,
) -> Vec<L::Slot> {
    let Drawing { t, obs, .. } = *drawing;
    objects.extend(obs.battlefield().iter().map(|&s| drawing.object(s)));
    // The other cards of each merged permanent, which the UI draws under it ([CR 731.2b]: "As
    // an object merges with a permanent, that object leaves its previous zone and becomes part
    // of an object on the battlefield").
    //
    // [CR 731.2b]: https://yawgatog.com/resources/magic-rules/#R7312b
    // A merged permanent with a mutating card over it keeps its own card in its slot, under a
    // copy effect: the card in the merged zone that it shows is the one over it, so the view
    // names the card under it by the permanent's own.
    // A card under it that was face down when the mutating card went over it stays face down,
    // and the view of a player who never saw it draws it so, with no name ([CR 731.2e]): "If
    // a merged permanent contains face-up and face-down components, the permanent's status is
    // determined by its topmost component."
    //
    // [CR 731.2e]: https://yawgatog.com/resources/magic-rules/#R7312e
    for &host in obs.battlefield() {
        let mut own = really(t, obs, host);
        let mut hidden = obs.shown().really(host).is_some() && obs.really(host).is_none();
        let top = name(t, obs, host);
        for s in obs.shown().pile(host) {
            let mut view = object_view(t, obs, s);
            if own.is_some() && view.name.as_deref() == top {
                view.name = own.take().map(str::to_owned);
                view.other_face = obs
                    .really(host)
                    .and_then(|card| t.def(card).other_face_name(FaceIx::FRONT))
                    .map(str::to_owned);
            } else if hidden && view.name.as_deref() == top {
                hidden = false;
                view.name = None;
                view.other_face = None;
                view.facing = Facing::Down;
            }
            objects.push(view);
        }
    }
    // Phased-out permanents are on the battlefield by their zone, but in no battlefield list:
    // the view still sends them, marked, after the rest ([CR 702.26b]): "a phased-out
    // permanent is treated as though it does not exist".
    //
    // [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    let phased_out = slots_by_id(obs.phased_out());
    let phased_out: Vec<L::Slot> = phased_out.collect();
    objects.extend(phased_out.iter().map(|&s| drawing.object(s)));
    phased_out
}

pub(super) fn pending_attackers<L: Layout>(moment: Moment<'_, L>) -> Option<Vec<ObjectId>> {
    let decision = match moment {
        Moment::Deciding(_, d, _)
        | Moment::Thinking {
            decision: Some(d), ..
        }
        | Moment::WaitingForHuman {
            decision: Some(d), ..
        } => Some(d),
        _ => None,
    };
    // The aim of an attack names the creatures being aimed.
    decision
        .filter(|d| d.prompt.purpose == Purpose::Attack && d.prompt.part == Part::Aim)
        .map(|d| slots(slots_by_id(d.about)))
}

/// Takes off the stack of `view`, a view of the game `s`, an opponent's ability whose cost is
/// still being paid by tapping permanents in place of mana: the viewer watches the permanents
/// tap before the activation lifts from its source. The controller's own view keeps the entry,
/// which says what they are paying for. A game does this as it draws a view; a view built from
/// a position alone ([`player_view`]) has it done here.
///
/// Returns the ability's source when it is an exhaust ability, for [`keep_exhaust_unused`].
#[must_use]
pub fn hold_back_activation_being_paid<L: Layout>(
    view: &mut PlayerView,
    t: &GameTable,
    s: &State<L>,
) -> Option<ObjectId> {
    if !matches!(s.pending(), Pending::Casting(_)) {
        return None;
    }
    let Some(StackItem::Ability {
        controller,
        taps_to_pay: Some(true),
        source,
        ..
    }) = view.stack.last()
    else {
        return None;
    };
    if *controller == Side::YOU {
        return None;
    }
    let source = *source;
    view.stack.pop();
    let ability = s.stack().last().and_then(|entry| entry.ability_in(t));
    source.filter(|_| ability.is_some_and(|ability| ability.limit() == Limit::Exhaust))
}

/// Counts as unused the exhaust ability of `source` that
/// [`hold_back_activation_being_paid`] took off the viewer's stack: the number beside its
/// source falls as the viewer sees the ability on the stack. The engine counts it used from
/// the start of its activation, so this is not part of what the position shows: a game
/// applies it after it keeps the view's objects for the next view.
///
/// An ability that an effect lets its controller activate again counts here too while it is
/// paid for, since the position doesn't tell the two apart.
pub fn keep_exhaust_unused(view: &mut PlayerView, source: Option<ObjectId>) {
    let Some(object) = (view.objects.iter_mut())
        .find(|object| Some(object.slot) == source && object.zone == ZoneName::Battlefield)
    else {
        return;
    };
    let left = (object.designations.iter_mut()).find_map(|designation| match designation {
        DesignationView::Exhaust { left } => Some(left),
        _ => None,
    });
    if let Some(left) = left {
        *left = left.saturating_add(1);
    } else {
        object
            .designations
            .push(DesignationView::Exhaust { left: 1 });
    }
}

/// Sets [`ObjectRecord::printing`] of each object in `view` whose card the viewer knows, to
/// `printing` of its object ID: which of its name's printings the slot shows, the same in both
/// seats' views (`crate::printings`). An object the viewer does not know shows none, so a
/// card's art says nothing about which card it is.
pub fn show_printings(
    view: &mut PlayerView,
    printing: impl Fn(ObjectId) -> Option<vellum_card_records::PrintingIx>,
) {
    for o in &mut view.objects {
        let shown = o.name.as_ref().and_then(|_| printing(o.slot));
        // Writing to an object kept from the view before copies its record.
        if o.printing != shown {
            o.printing = shown;
        }
    }
}

/// The members of an unordered object set, in the protocol's object ID order.
pub fn slots_by_id<S: SlotId>(objects: vellum_engine::Bitboard<S>) -> impl Iterator<Item = S> {
    objects.sorted(|slot| slot).into_iter()
}

/// Slots as the protocol numbers them. A set of objects is sent in the candidate order.
pub fn slots<S: SlotId>(slots: impl IntoIterator<Item = S>) -> Vec<ObjectId> {
    slots.into_iter().map(|slot| ObjectId(slot.num())).collect()
}

/// The name of the face up of the object in `slot`, if the viewer knows it; for a face-down
/// permanent, the name of its card, which it turns face up with (CR 712.12a).
pub fn name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<&'static str> {
    let face = match obs.object(slot).face() {
        face if face.is_face_down() => FaceIx::FRONT,
        face => face,
    };
    face_name(t, obs, slot, face)
}

/// The name of face `face` of the object in `slot`, if the viewer knows it: a copy's is the
/// copied card's (CR 707.2), since a token copy is a token of that card.
pub(super) fn face_name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    face: FaceIx,
) -> Option<&'static str> {
    Some(t.def(obs.card(slot)?).face_name(face))
}

/// The owner and controller of the object in `slot`, as the viewer sees them. A card in a
/// shared library or graveyard has no owner: its record names one fixed side for both.
fn owner_and_controller<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> (Side, Side) {
    match obs.object(slot).owner() {
        Some(owner) if !obs.shown().in_shared_zone(slot) => {
            (side(obs, owner), side(obs, obs.controller(slot)))
        }
        _ => (SHARED_PILE_SIDE, SHARED_PILE_SIDE),
    }
}

/// Whether a face-up permanent is still counting down a paid impending cost.
fn impending<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> bool {
    !obs.object(slot).face().is_face_down()
        && obs.memos(slot).paid(CastingKind::Impending)
        && vellum_engine::UnsignedNumber::to_u64(obs.counters(slot).get(CounterKind::Time)) > 0
}

/// Whether a visible permanent is showing the back face of a transforming double-faced card
/// ([CR 712.1]). Uses the observed face and card so hidden objects and modal double-faced cards
/// never report transformed.
///
/// [CR 712.1]: https://yawgatog.com/resources/magic-rules/#R7121
fn is_transformed<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    obs.object(slot).face() == FaceIx::BACK
        && obs
            .card(slot)
            .is_some_and(|card| t.def(card).shape == Shape::Transforming)
}

/// The names of what a permanent chose as it entered, in the order it chose: "Opponent, Another
/// card" for one that chose a player and a card name. None if it chose nothing.
fn chosen_names<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    values: &[ChosenValue<L>],
) -> Option<String> {
    let names: Vec<String> = (values.iter())
        .map(|&value| chosen_name(t, obs, value))
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// What a permanent chose as it entered, by name; a player by their side of the table.
pub(super) fn chosen_name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    value: ChosenValue<L>,
) -> String {
    match value {
        ChosenValue::Player(seat) => side(obs, seat).label().to_owned(),
        _ => value.name(t),
    }
}

#[allow(clippy::too_many_lines, reason = "one record, field by field")]
fn object_view<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> ObjectView {
    let o = obs.object(slot);
    let on_battlefield = o.zone() == Zone::Battlefield;
    let derived = characteristics(t, obs, slot);
    let types = derived.map_or(Types::NONE, |d| d.types);
    let creature = types.contains(Types::CREATURE);
    let permanent_pt = derived.filter(|_| creature).map(|d| (d.power, d.toughness));
    let (text, type_line) = super::rules_text::object_rules(t, obs, slot);
    let (owner, controller) = owner_and_controller(obs, slot);
    // A secret choice is shown to the player who made it alone.
    let mut chosen: Vec<ChosenValue<L>> = obs.shown().all_chosen(slot).collect();
    chosen.extend(obs.secret_choice(slot).filter(|_| chosen.is_empty()));
    let class_bars = class_bars(t, obs, slot, on_battlefield);
    let designations = designations(t, obs, slot, on_battlefield, !class_bars.is_empty());
    let doors = doors(t, obs, slot);
    ObjectView::from(ObjectRecord {
        slot: ObjectId(slot.num()),
        zone: o.zone().into(),
        owner,
        controller,
        name: doors
            .as_ref()
            .map_or_else(|| name(t, obs, slot).map(str::to_owned), DoorsView::name),
        // Which copy of its name a card is, the engine cannot say: the game sets it
        // ([`show_printings`]).
        printing: None,
        other_face: (obs.other_face_name(t, slot))
            .filter(|_| doors.is_none())
            .map(str::to_owned),
        doors,
        transformed: on_battlefield && is_transformed(t, obs, slot),
        facing: if o.face().is_face_down() {
            Facing::Down
        } else {
            Facing::Up
        },
        token: o.is_token(),
        count: obs.shown().multiplicity(slot),
        tapped: o.is_tapped(),
        // CR 702.10b: "If a creature has haste, it can attack" even if it just entered.
        // CR 702.10c likewise lets its controller activate abilities with tap or untap costs.
        summoning_sick: creature
            && o.is_summoning_sick()
            && !derived.is_some_and(|d| d.keywords.contains(Keywords::HASTE)),
        damage: vellum_engine::Number::to_i64(o.damage()),
        counters: counter_views(obs, slot),
        // CR 702.26b: a phased-out permanent "does not exist", so it has no layer results.
        saga_chapters: saga_chapters(t, obs, slot, o.on_battlefield() && !o.face().is_face_down()),
        class_bars,
        types: CardType::ALL
            .iter()
            .filter(|&&(bit, _)| types.contains(bit))
            .map(|&(_, ty)| ty)
            .collect(),
        impending: on_battlefield && !creature && impending(obs, slot),
        pt: super::defined_pt::shown(t, obs, slot, permanent_pt),
        copy_pt: super::defined_pt::copy(t, obs, slot),
        copy_name: super::defined_pt::copy_name(t, obs, slot),
        ward: face_down_ward(t, obs, slot),
        keywords: derived.map_or_else(Vec::new, |d| {
            Keyword::ALL
                .iter()
                .filter(|&&(bit, _)| d.keywords.contains(bit))
                .map(|&(_, k)| k)
                .collect()
        }),
        ability_changes: ability_changes::of(t, obs, slot),
        devotion: objects::devotion(t, obs, slot),
        station: objects::station(t, obs, slot),
        evidence: super::evidence::of(t, obs, slot),
        undergrowth: super::undergrowth::of(t, obs, slot),
        escape: super::escape::of(t, obs, slot),
        condition_progress: super::progress::of(t, obs, slot),
        cost: cost_to_cast(t, obs, slot),
        mana_ability: on_battlefield && has_mana_ability(t, obs, slot),
        attached_to: o.attached_to().map(ObjectId::of),
        exiled_by: obs.memos(slot).exiled_until().map(ObjectId::of),
        // A card with cipher is shown under the creature it is encoded on, and a card with haunt
        // under the creature it haunts.
        exiled_with: (obs.memos(slot).exiled_with())
            .or_else(|| obs.memos(slot).encoded_on())
            .or_else(|| obs.memos(slot).haunts())
            .map(ObjectId::of),
        phased_out: o.is_phased_out(),
        part_of: obs.memos(slot).iter().find_map(|memo| match memo {
            Memo::PartOf(host) => Some(ObjectId(host.num())),
            _ => None,
        }),
        // A merged permanent's cards are drawn under it instead ([`player_view`]).
        really: really(t, obs, slot)
            .filter(|_| obs.shown().pile(slot).next().is_none())
            .map(str::to_owned),
        chosen_player: matches!(chosen[..], [ChosenValue::Player(_)]),
        chosen: chosen_names(t, obs, &chosen),
        anchored: super::rules_text::anchored(t, obs, slot),
        text,
        type_line,
        granted: super::rules_text::granted_text(t, obs, slot),
        custom_colors: None,
        token_printing: crate::card_records::shown_token_printing(t, obs, slot, &o),
        combat: combat_view(obs, &o),
        named_counters: Vec::new(),
        doesnt_untap: objects::doesnt_untap(t, obs, slot),
        skips_next_untap: on_battlefield && objects::skips_next_untap(t, obs, slot),
        renowned: on_battlefield && obs.shown().marks(slot).contains(ObjectMarks::RENOWNED),
        paired_with: on_battlefield
            .then(|| obs.shown().paired_with(slot))
            .flatten()
            .map(|partner| ObjectId(partner.num())),
        hidden_pick: (owner == Side::YOU || on_battlefield) && obs.hidden_picks().contains(slot),
        private: private(obs, slot, owner),
        revealed_top: false,
        castable_from_graveyard: false,
        only_aftermath: false,
        playable_from_their_hand: false,
        castable_from_exile: false,
        castable_from_exile_later: false,
        opponent_exile_player: None,
        entered_exile_this_turn: false,
        exile_permission: None,
        exile_cast_kind: None,
        exile_status: None,
        designations,
    })
}

/// Whether the card in `slot`, owned by the viewer's `owner` side, lies in the viewer's library
/// known to them and not to the opponent: a card of a private look, such as the top four cards
/// a loyalty ability lets its controller look at. A card in a library is in a hidden zone
/// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Library and hand are
/// hidden zones, even if all the cards in one such zone happen to be revealed."
fn private<L: Layout>(obs: Observation<'_, L>, slot: L::Slot, owner: Side) -> bool {
    owner == Side::YOU
        && obs.object(slot).zone() == Zone::Library
        && obs.knows(slot)
        && obs
            .shown()
            .opponents_of(obs.viewer())
            .in_seat_order()
            .all(|opponent| !obs.shown().knows(opponent, slot))
}

/// The name of the card the permanent in `slot` really is, when a copy effect shows another
/// ([CR 707.2]).
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
fn really<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<&'static str> {
    if !obs.knows(slot) || obs.object(slot).zone() != Zone::Battlefield {
        return None;
    }
    let card = t.def(obs.really(slot)?).face_name(FaceIx::FRONT);
    (Some(card) != name(t, obs, slot)).then_some(card)
}

/// Whether the face up of the object in `slot` has a mana ability ([CR 605.1a]): "An activated
/// ability is a mana ability if it meets all of the following criteria". A face-down permanent
/// has none, having no text ([CR 708.2a]): "a 2/2 face-down creature with no text, no name, no
/// subtypes, and no mana cost". False for an object the viewer does not know.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
fn has_mana_ability<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let face = obs.object(slot).face();
    !face.is_face_down()
        && obs.card(slot).is_some_and(|card| {
            t.def(card)
                .face(face)
                .abilities
                .iter()
                .any(|a| a.kind() == AbilityKind::Mana)
        })
}

/// An object's types, power, toughness and keywords as the view shows them.
#[derive(Clone, Copy)]
struct Shown {
    types: Types,
    power: i64,
    toughness: i64,
    keywords: Keywords,
}

/// The characteristics of the permanent in `slot`: after continuous effects, or for a
/// phased-out permanent, which has no layer results, those printed on its face up, as it is
/// treated as though it does not exist ([CR 702.26b]): "a phased-out permanent is treated as
/// though it does not exist". A face-down spell uses its public face ([CR 708.2a]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
fn characteristics<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<Shown> {
    let object = obs.object(slot);
    let face = if object.zone() == Zone::Battlefield {
        if !object.is_phased_out() {
            let d = obs.derived(slot);
            return Some(Shown {
                types: d.types,
                power: vellum_engine::Number::to_i64(d.power),
                toughness: vellum_engine::Number::to_i64(d.toughness),
                keywords: d.keywords,
            });
        }
        t.def(obs.card(slot)?).face(object.face())
    } else if object.zone() == Zone::Stack && object.face().is_face_down() {
        vellum_engine::card::FACE_DOWN_COPY.face(object.face())
    } else {
        return None;
    };
    Some(Shown {
        types: face.types,
        power: i64::from(face.power.unwrap_or(0)),
        toughness: i64::from(face.toughness.unwrap_or(0)),
        keywords: face.keywords,
    })
}

/// Whether ability `index` of `list` is triggered, and how many paragraphs of the face's text
/// say abilities of its kind (triggered, or activated) before the one that says it, so the UI
/// finds its paragraph.
pub(super) fn ability_order(list: &[Ability], index: u8) -> (bool, u8) {
    // Triggered, or activated (mana abilities are written as activated ones are); the other
    // kinds have no paragraph of their own to find.
    let class = |a: &Ability| match a.kind() {
        AbilityKind::Triggered => Some(true),
        AbilityKind::Activated | AbilityKind::Mana => Some(false),
        _ => None,
    };
    let kind = list.get(usize::from(index)).and_then(class) == Some(true);
    let nth = paragraphs_before(list, usize::from(index), |a| class(a) == Some(kind));
    (kind, nth)
}

/// How many paragraphs of a face's text say abilities of one kind (those `of_kind` accepts)
/// before the one that says ability `index` of `list`: an ability said in the paragraph of
/// the one before it ([`Ability::shares_paragraph`]) has none of its own, as the attack
/// trigger of "Whenever this creature enters or attacks" does.
pub(super) fn paragraphs_before(
    list: &[Ability],
    index: usize,
    of_kind: impl Fn(&Ability) -> bool,
) -> u8 {
    let own = |a: &&Ability| of_kind(a) && !a.shares_paragraph();
    let before = list.iter().take(index).filter(own).count();
    // Said in the paragraph before its own, it is the last of those counted.
    let shares = list
        .get(index)
        .is_some_and(|a| of_kind(a) && a.shares_paragraph());
    // None is counted where the paragraph before is another kind's, as a special action's after a
    // static ability is.
    u8::try_from(before.saturating_sub(usize::from(shares)))
        .expect("a face has fewer than 256 abilities")
}

/// Whether the view says it is day or night: nothing until a card makes it either.
fn day_night(state: vellum_engine::DayNight) -> Option<super::DayNight> {
    match state {
        vellum_engine::DayNight::Neither => None,
        vellum_engine::DayNight::Day => Some(super::DayNight::Day),
        vellum_engine::DayNight::Night => Some(super::DayNight::Night),
    }
}
