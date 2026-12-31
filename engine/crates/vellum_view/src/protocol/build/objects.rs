//! Per-object subviews: hand costs, combat roles, counters, and whether it stays tapped.

use vellum_card::{
    Amount, CastingIx, CastingOption, Colors, Designation, FaceIx, Limit, Node, PileSide, Players,
    Sector,
};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::state::{
    AttackTarget, CombatRole, CounterKind, Memo, Object, ObjectMarks, TriggeredAbility, Zone,
};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Observation, SlotId as _};

use super::super::{
    AttractionView, Combat, CounterView, DesignationView, Door, DoorsView, LevelBar, ObjectId,
    PileSideView, SectorView, StationView,
};

/// The colors circled on the card in `slot`, or on the card it is a copy of, as its player built
/// their deck ([CR 207.5]). The inspector lists them as it does a color chosen as a permanent
/// entered.
///
/// [CR 207.5]: https://yawgatog.com/resources/magic-rules/#R2075
pub(super) fn circled<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<ChosenValue<L>> {
    let colors = obs.shown().deck_colors(t, slot);
    (colors != Colors::NONE).then_some(ChosenValue::Color(colors))
}

/// What the card in `slot` would cost its caster now, when that differs from its printed cost:
/// a card in the viewer's own hand, or one in exile that the viewer may cast. An opponent of
/// the player who may cast it is shown no cost. A card its discarder may cast from a graveyard
/// only for its mayhem cost shows that cost to every player, since a graveyard is public. In a
/// shared graveyard it does so only to its discarder, in whose hand row alone the table shows it.
pub(super) fn cost_to_cast<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let object = obs.object(slot);
    // A card the viewer may cast from the top of their library, or from exile, for life rather
    // than its mana cost (see CR 118.9) shows the life: "4 life".
    if matches!(object.zone(), Zone::Library | Zone::Exile) && obs.knows(slot) {
        let life =
            vellum_engine::life_cost_for_mana(obs.shown(), t, obs.viewer(), slot, FaceIx::FRONT);
        if life.is_some() || object.zone() == Zone::Library {
            return life.map(|life| format!("{life} life"));
        }
    }
    // So does a commander whose tax is paid with life.
    if object.zone() == Zone::Command
        && let Some(life) = vellum_engine::commander_life_cost(obs.shown(), t, obs.viewer(), slot)
    {
        // The life is beside the mana cost, which cost changes may still alter.
        let mana = match vellum_engine::cost_in_hand(obs.shown(), t, slot) {
            Some(cost) => vellum_card_text::mana_text(
                cost.map_generic(|n| u32::try_from(n).unwrap_or(u32::MAX)),
            ),
            None => vellum_card_text::mana_text(obs.shown().copiable(slot).face(t).cost),
        };
        return Some(format!("{mana}, {life} life"));
    }
    // A card the viewer may cast from their graveyard for life beside its other costs (see
    // CR 118.8) shows both: "{2}, 3 life".
    if object.zone() == Zone::Graveyard
        && let Some(life) = vellum_engine::graveyard_life_cost(obs.shown(), t, obs.viewer(), slot)
    {
        let mana = obs.shown().copiable(slot).face(t).cost;
        return Some(format!(
            "{}, {life} life",
            vellum_card_text::mana_text(mana)
        ));
    }
    let cost = if object.zone() == Zone::Exile {
        vellum_engine::cost_from_exile(obs.shown(), t, obs.viewer(), slot)
    } else if object.zone() == Zone::Hand && object.owner() != Some(obs.viewer()) {
        vellum_engine::cost_from_their_hand(obs.shown(), t, obs.viewer(), slot)
    } else if object.owner() == Some(obs.viewer())
        || object.zone() == Zone::Graveyard
            && (!obs.shown().shares_zones()
                || obs.shown().discarded_this_turn_by(slot) == Some(obs.viewer()))
    {
        vellum_engine::cost_in_hand(obs.shown(), t, slot)
    } else {
        None
    }?;
    Some(vellum_card_text::mana_text(
        cost.map_generic(|n| u32::try_from(n).unwrap_or(u32::MAX)),
    ))
}

/// The lights of the object in `slot`, if the viewer sees an Attraction there: a copy of one has the
/// lights of the printing it copied.
pub(super) fn attraction<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<AttractionView> {
    if !t.has_attractions() || !obs.knows(slot) || obs.object(slot).face().is_face_down() {
        return None;
    }
    let card = t.attraction_card(obs.copiable(slot)?.record(t).0)?;
    Some(AttractionView {
        set: card.set.to_owned(),
        number: card.number.to_owned(),
        lights: card.lights.mask(),
    })
}

/// The ward ability of a face-down permanent or spell in `slot`, written as its rules text writes
/// it ([`ward_words`]). Disguise and cloak give it to the face-down permanent, and disguise to the
/// spell. A ward with any other cost is left to the inspector's text.
pub(super) fn face_down_ward<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let o = obs.object(slot);
    if !o.face().is_face_down() {
        return None;
    }
    if o.on_battlefield() {
        return ward_words((obs.shown().abilities(t, slot)).map(|(_, ability)| ability));
    }
    (o.zone() == Zone::Stack)
        .then(|| spell_ward(o.face()))
        .flatten()
}

/// The ward ability a spell cast face down with the face `face` has ([CR 702.168a]): "You
/// may cast this card as a 2/2 face-down creature with ward {2}".
///
/// [CR 702.168a]: https://yawgatog.com/resources/magic-rules/#R702168a
pub(super) fn spell_ward(face: FaceIx) -> Option<String> {
    ward_words(vellum_engine::card::FACE_DOWN_COPY.face(face).abilities)
}

/// The first ward among `abilities` whose cost is mana alone, after a space, "Ward {2}"
/// ([CR 702.21a]: "Ward [cost] means “Whenever this permanent becomes the target of a spell or
/// ability an opponent controls, counter that spell or ability unless that player pays
/// [cost].”").
///
/// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
fn ward_words<'a>(
    abilities: impl IntoIterator<Item = &'a vellum_engine::card::Ability>,
) -> Option<String> {
    let cost = (abilities.into_iter()).find_map(vellum_engine::card::Ability::ward_cost)?;
    cost.parts()
        .is_empty()
        .then(|| format!("Ward {}", vellum_card_text::mana_text(cost.mana)))
}

/// How the permanent `o` takes part in combat, as the viewer of `obs` sees it, if it does:
/// which planeswalker or battle an attacker attacks, which player it attacks where the game
/// began with more than two players, whether that target has left, and what a blocker blocks.
pub(super) fn combat_view<L: Layout>(obs: Observation<'_, L>, o: &Object<L>) -> Option<Combat> {
    match o.combat() {
        CombatRole::Attacking {
            target, blocked, ..
        } => Some(Combat::Attacking {
            planeswalker: match target {
                AttackTarget::Planeswalker(walker) | AttackTarget::Battle(walker) => {
                    Some(ObjectId(walker.num()))
                }
                AttackTarget::Player(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_) => None,
            },
            player: match target {
                AttackTarget::Player(player) if obs.shown().seated().count() > 2 => {
                    Some(super::players::side(obs, *player))
                }
                _ => None,
            },
            target_departed: target.is_removed().then_some(true),
            blocked: *blocked,
        }),
        CombatRole::Blocking { attackers, .. } => Some(Combat::Blocking {
            attacker: attackers.first().map(ObjectId::of),
            additional: attackers.iter().skip(1).map(ObjectId::of).collect(),
        }),
        CombatRole::None => None,
    }
}

pub(super) fn counter_views<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Vec<CounterView> {
    obs.counters(slot)
        .iter()
        .map(|(kind, count)| CounterView {
            kind: kind.into(),
            count: vellum_engine::Number::to_i64(count),
        })
        .collect()
}

/// The designations of the permanent in `slot` that the view shows ([`DesignationView`]): a
/// Class's level, from its memo or 1 without one, when `class` says it is a Class, whether a Case
/// is solved, monstrous, saddled, suspected, harnessed, prepared, earthbent, a battle's protector, its sector and the
/// number of unused exhaust abilities. Spells also show changes of color.
/// Designations are public.
pub(super) fn designations<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    on_battlefield: bool,
    class: bool,
) -> Vec<DesignationView> {
    let mut out = Vec::new();
    // CR 613.1e: “Layer 5: Color-changing effects are applied.” Compare with the
    // copiable face, including for a face-down object, never the hidden card beneath.
    // CR 702.26b: a phased-out permanent “does not exist” for this purpose.
    let object = obs.object(slot);
    let state = obs.shown();
    // CR 903.4b: the player "reveals that choice as they put their commander into the command zone".
    if object.on_battlefield()
        || object.zone() == Zone::Stack
        || (object.zone() == Zone::Command && state.defined_commander_color(t, slot).is_some())
    {
        let colors = state.colors(t, slot);
        if colors != state.copiable(slot).colors(t) {
            out.push(DesignationView::ChangedColors { colors: colors.0 });
        }
    }
    if object.zone().is_public() && state.has_sheets() {
        out.extend(
            (state.stickers(slot).iter()).map(|placed| DesignationView::Sticker {
                sheet: placed.sheet.number(),
                slot: placed.id.slot,
            }),
        );
    }
    if !on_battlefield {
        return out;
    }
    let memos = obs.memos(slot);
    if class {
        let level = memos
            .iter()
            .find_map(|memo| match memo {
                Memo::ClassLevel(level) => Some(level),
                _ => None,
            })
            .unwrap_or(1);
        out.push(DesignationView::Level { level });
    }
    if memos.iter().any(|memo| memo == Memo::Solved) {
        out.push(DesignationView::Solved);
    } else if is_case(t, obs, slot) {
        out.push(DesignationView::Unsolved);
    }
    if memos.iter().any(|memo| memo == Memo::Monstrous) {
        out.push(DesignationView::Monstrous);
    }
    let marks = obs.shown().marks(slot);
    for (mark, view) in [
        (ObjectMarks::SADDLED, DesignationView::Saddled),
        (ObjectMarks::SUSPECTED, DesignationView::Suspected),
        (ObjectMarks::HARNESSED, DesignationView::Harnessed),
    ] {
        if marks.contains(mark) {
            out.push(view);
        }
    }
    if shows_commander(obs, slot) {
        out.push(DesignationView::Commander);
    }
    if memos.iter().any(|memo| matches!(memo, Memo::Prepared(_))) {
        out.push(DesignationView::Prepared);
    }
    if earthbent(obs, slot) {
        out.push(DesignationView::Earthbent);
    }
    if sacrificed_at_cleanup(t, obs, slot) {
        out.push(DesignationView::SacrificedAtCleanup);
    }
    if memos.iter().any(|memo| matches!(memo, Memo::RingBearer(_))) {
        out.push(DesignationView::RingBearer);
    }
    if let Some(protector) = memos.iter().find_map(|memo| match memo {
        Memo::Protector(player) => Some(player),
        _ => None,
    }) {
        out.push(DesignationView::Protector {
            side: super::players::side(obs, protector),
        });
    }
    if let Some(sector) = obs.shown().sector_of(slot) {
        out.push(DesignationView::Sector {
            sector: match sector {
                Sector::Alpha => SectorView::Alpha,
                Sector::Beta => SectorView::Beta,
                Sector::Gamma => SectorView::Gamma,
            },
        });
    }
    let side_view = |side| match side {
        PileSide::Left => PileSideView::Left,
        PileSide::Right => PileSideView::Right,
    };
    let in_piles = obs.shown().piles_of(slot).into_iter().map(side_view);
    out.extend(in_piles.map(|side| DesignationView::InPile { side }));
    let labels = obs.shown().attack_labels(slot).into_iter().map(side_view);
    out.extend(labels.map(|side| DesignationView::BlockedFromPile { side }));
    let left = exhausts_left(t, obs, slot);
    if left > 0 {
        out.push(DesignationView::Exhaust { left });
    }
    out
}

/// Whether the permanent in `slot` is a commander the viewer can tell is one ([CR 903.3]): "This
/// designation is not a characteristic of the object represented by the card; rather, it is an
/// attribute of the card itself." A merged or melded permanent shows it for any of its cards. A
/// face-down card says nothing to a player who doesn't know it. A game with no commander pays
/// one test.
///
/// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
fn shows_commander<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let s = obs.shown();
    s.has_commanders()
        && std::iter::once(slot)
            .chain(s.pile(slot))
            .any(|card| s.is_commander(card) && obs.knows(card))
}

/// Whether the face up of the permanent in `slot` prints a "To solve" ability ([CR 720.3a]). A copy
/// of a Case prints it too. A game with no Class or Case pays one capability test.
///
/// [CR 720.3a]: https://yawgatog.com/resources/magic-rules/#R7203a
fn is_case<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let face = obs.object(slot).face();
    if face.is_face_down() || !t.can(Capability::DesignatedAbilities) {
        return false;
    }
    obs.card(slot).is_some_and(|card| {
        (t.def(card).face(face).abilities.iter()).any(|a| a.designation() == Designation::ToSolve)
    })
}

/// How many exhaust abilities that the permanent in `slot` has now were never activated
/// ([CR 702.177a]): "Exhaust — [Cost]: [Effect]" means "[Cost]: [Effect]. Activate only once."
/// An activation counts from its beginning, so a countered ability is used too. A game that
/// limits no ability pays one capability test.
///
/// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
fn exhausts_left<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> u8 {
    if !t.can(Capability::AbilityUsedThisTurn) {
        return 0;
    }
    let s = obs.shown();
    let left = (s.abilities(t, slot))
        .filter(|(at, ability)| ability.limit() == Limit::Exhaust && !s.used_once(t, slot, *at))
        .count();
    u8::try_from(left).unwrap_or(u8::MAX)
}

/// Whether a delayed ability waits to sacrifice the permanent in `slot` at the next cleanup step,
/// because its spell was cast as though it had flash ([CR 603.7]): "An effect may create a
/// delayed triggered ability that can do something at a later time." The waiting ability is the
/// only record of it, so a game without one reads an empty list.
///
/// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
fn sacrificed_at_cleanup<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let s = obs.shown();
    let object = s.object_ref(slot);
    s.delayed().iter().any(|d| {
        d.info.object == Some(object)
            && (0u8..)
                .zip(t.def(d.of.card).face(d.of.face).casting)
                .any(|(index, option)| {
                    matches!(option, CastingOption::FlashUntilCleanup)
                        && d.of.ability == TriggeredAbility::from_casting(CastingIx::new(index))
                })
    })
}

/// Whether an earthbend's delayed ability waits for the permanent in `slot` to leave
/// ([CR 701.66a]): "When that land dies or is put into exile, return it to the battlefield
/// tapped under your control." The waiting ability is the only record of it, so a game
/// without earthbend reads an empty list.
///
/// [CR 701.66a]: https://yawgatog.com/resources/magic-rules/#R70166a
fn earthbent<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let s = obs.shown();
    let object = s.object_ref(slot);
    s.delayed()
        .iter()
        .any(|d| d.of.ability.is_earthbend() && d.info.object == Some(object))
}

/// Chapter counts are public only for face-up permanents.
pub(super) fn saga_chapters<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    face_up_permanent: bool,
) -> Option<u8> {
    if !face_up_permanent || !t.can(vellum_engine::table::Capability::Saga) {
        return None;
    }
    vellum_engine::saga_chapters(obs.shown(), t, slot)
}

/// The level bars of the face up of the permanent in `slot`, in the order its text prints them,
/// each with the paragraph that says it ([`super::ObjectRecord::class_bars`]); none unless it is a
/// face-up Class on the battlefield, as `on_battlefield` says. A game with no Class pays one
/// capability test.
/// The doors of a Room on the battlefield, which every player sees.
pub(super) fn doors<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<DoorsView> {
    let up = obs.shown().room_face(t, slot)?;
    let def = t.def(obs.card(slot)?);
    let door = |door: vellum_card::Door| Door {
        name: def.face_name(door.face()).to_owned(),
        unlocked: door.is_unlocked(up),
    };
    Some(DoorsView {
        left: door(vellum_card::Door::Left),
        right: door(vellum_card::Door::Right),
    })
}

pub(super) fn class_bars<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    on_battlefield: bool,
) -> Vec<LevelBar> {
    let face = obs.object(slot).face();
    if !on_battlefield
        || face.is_face_down()
        || !t.can(vellum_engine::table::Capability::DesignatedAbilities)
    {
        return Vec::new();
    }
    let Some(card) = obs.card(slot) else {
        return Vec::new();
    };
    let abilities = t.def(card).face(face).abilities;
    (abilities.iter().enumerate())
        .filter_map(|(i, a)| match a.designation() {
            Designation::LevelUp(level) => Some(LevelBar {
                level,
                nth: super::ability_order(
                    abilities,
                    u8::try_from(i).expect("a face has fewer than 256 abilities"),
                )
                .1,
            }),
            _ => None,
        })
        .collect()
}

/// Arena displays the devotion a permanent reads even when it is not a creature
/// (`3yHFc9e6JEM` 26:00). Read its current abilities so that copies count as well.
pub(super) fn devotion<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<u64> {
    let object = obs.object(slot);
    if !t.can(vellum_engine::table::Capability::Devotion)
        || !object.on_battlefield()
        || object.face().is_face_down()
    {
        return None;
    }
    let state = obs.shown();
    let colors = state.abilities(t, slot).find_map(|(_, ability)| {
        let mut found = None;
        ability.walk(&mut |node| {
            if let Node::Amount(Amount::Devotion {
                players: Players::You,
                colors,
            }) = node
            {
                found.get_or_insert(*colors);
            }
        });
        found
    })?;
    let colors = state.words_of(slot).colors_of(colors);
    let count = state.devotion_of(t, obs.controller(slot), colors);
    Some(u64::try_from(count).unwrap_or(u64::MAX))
}

/// The charge counters and the station symbols of a face-up permanent that has a symbol
/// ([CR 722.2a]). Read its current abilities, so that a copy counts and a permanent that has
/// lost its abilities shows none. Another card's "as long as it has N or more charge counters on
/// it" is no station symbol, so the permanent must have a station ability as well. No game
/// without a station ability looks for one: station's effect reads the creature its cost tapped,
/// which sets the capability asked first.
///
/// [CR 722.2a]: https://yawgatog.com/resources/magic-rules/#R7222a
pub(super) fn station<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<StationView> {
    let object = obs.object(slot);
    if !t.can(vellum_engine::table::Capability::ReadsPaid)
        || !object.on_battlefield()
        || object.face().is_face_down()
    {
        return None;
    }
    let state = obs.shown();
    if !state
        .abilities(t, slot)
        .any(|(_, ability)| ability.is_station())
    {
        return None;
    }
    let thresholds = state
        .abilities(t, slot)
        .filter_map(|(_, ability)| Some(u32::from(ability.layer()?.station_threshold()?)));
    let counters =
        vellum_engine::UnsignedNumber::to_u64(obs.counters(slot).get(CounterKind::Charge));
    StationView::of(counters, thresholds)
}

/// The permanents the tapped permanent in `slot` holds (`ObjectView::holds`). Only a permanent
/// holds an effect, so any other object answers none.
pub(super) fn holds<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Vec<ObjectId> {
    obs.shown()
        .held_while_tapped(slot)
        .map(|held| ObjectId(held.num()))
        .collect()
}

/// Whether the table marks a permanent as staying tapped, as MTG Arena chains it.
/// A rule or effect can keep it tapped in its controller's untap step. A stun counter also
/// replaces untapping ([CR 122.1d]: "If a permanent with a stun counter on it would become
/// untapped, instead remove a stun counter from it.").
///
/// [CR 122.1d]: https://yawgatog.com/resources/magic-rules/#R1221d
pub(super) fn doesnt_untap<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> bool {
    let object = obs.object(slot);
    object.zone() == Zone::Battlefield
        && object.is_tapped()
        && (vellum_engine::UnsignedNumber::to_u64(obs.counters(slot).get(CounterKind::Stun)) > 0
            || vellum_engine::stays_tapped_in_untap(obs.shown(), t, slot))
}

/// Whether the permanent in `slot` carries a mark that keeps it tapped through its
/// controller's next untap step: a skip mark, or an exert by its controller (see CR 701.43a:
/// "you choose to have it not untap during your next untap step"). One exerted by a player who
/// no longer controls it untaps in its controller's untap step. Without
/// `Capability::SkipsUntap` no game writes either mark. An effect may also keep it tapped by name,
/// or by its type, through its controller's next untap step.
pub(super) fn skips_next_untap<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> bool {
    if !t.can(Capability::SkipsUntap) {
        return false;
    }
    let controller = obs.controller(slot);
    let kept = obs.shown().kept_tapped(controller);
    if !kept.is_empty() && obs.shown().types(t, slot).intersects(kept) {
        return true;
    }
    if obs.shown().named_kept_tapped(controller).contains(slot) {
        return true;
    }
    let marked = |memo: Memo<L>| {
        matches!(memo, Memo::Marks(m)
            if m.intersects(ObjectMarks::SKIPS_NEXT_UNTAP) || m.exerter() == Some(controller))
    };
    obs.memos(slot).iter().any(marked)
}
