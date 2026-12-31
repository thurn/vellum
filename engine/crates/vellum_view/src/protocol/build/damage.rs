//! Public inspector lines for pending effects that prevent or redirect damage. Each view reads
//! the effects still in the store, so consuming a shield or ending its duration removes its line.

use vellum_card::{AbilityKind, Players, Recipients, Rewrite, Types};
use vellum_engine::state::{
    Affects, ContinuousEffect, DamageEffect, ObjectRef, Payload, ShieldFilter, ShieldLimit,
    ShieldScope,
};
use vellum_engine::{Bitboard, GameTable, Layout, Number as _, Observation, Zone};
use vellum_messages::Msg;
use vellum_protocol::protocol::{ObjectId, Side, TargetRef, WaitingDamage};

use super::{name, side};

pub(super) fn waiting<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
) -> (Vec<WaitingDamage>, Bitboard<L::Slot>) {
    let s = obs.shown();
    if !s.has_prevention_shields() && !s.has_damage_effects() {
        return (Vec::new(), Bitboard::EMPTY);
    }
    let mut lines = Vec::new();
    let mut marks = Bitboard::EMPTY;
    for effect in s.effects() {
        let card = t.def(effect.source).name;
        match effect.payload {
            Payload::Prevent(shield)
                if shield.scope == ShieldScope::CombatToAndBy
                    && shield.limit == ShieldLimit::All
                    && let ShieldFilter::CreatedBy(by) = shield.filter =>
            {
                let Some(on) = effect.affected.as_object().filter(|&r| present(obs, r)) else {
                    continue;
                };
                marks.insert(on.slot);
                let source = present(obs, by).then(|| {
                    marks.insert(by.slot);
                    ObjectId::of(by.slot)
                });
                lines.push(WaitingDamage {
                    source,
                    protected: Some(TargetRef::Object {
                        slot: ObjectId::of(on.slot),
                    }),
                    line: Msg::hud_inspector_damage_combat(card, permanent_name(t, obs, on)),
                });
            }
            Payload::Prevent(shield) => {
                let from = match shield.filter {
                    ShieldFilter::Source(chosen) => chosen.object(),
                    ShieldFilter::SourceOfColors(source, _) => source,
                    ShieldFilter::SourceDealsTo(rider) => rider.source(),
                    ShieldFilter::SourceDealsToPlayer(rider) => rider.source(),
                    ShieldFilter::DealsBack(rider) => rider.source(),
                    _ => continue,
                };
                let (source, by) = public_source(t, obs, from);
                let protected = match shield.scope {
                    ShieldScope::ToAnything => None,
                    _ => Some(effect.affected),
                };
                let (protected, to) = recipient(t, obs, protected);
                let line = match shield.limit {
                    ShieldLimit::NextTime
                    | ShieldLimit::NextTimeAllBut(_)
                    | ShieldLimit::NextTimeHalf
                    | ShieldLimit::NextTimeUpTo(_) => Msg::hud_inspector_damage_next(card, by, to),
                    ShieldLimit::All => Msg::hud_inspector_damage_all(card, by, to),
                    ShieldLimit::Next(n) => {
                        Msg::hud_inspector_damage_amount(card, n.to_i64(), by, to)
                    }
                };
                lines.push(WaitingDamage {
                    source,
                    protected,
                    line,
                });
            }
            Payload::Damage(damage) if damage.remaining() > 0 && damage.from().is_none() => {
                lines.extend(limited(t, obs, card, effect.affected, damage, &mut marks));
            }
            Payload::Damage(damage) if let Some(from) = damage.from() => {
                lines.extend(from_source(t, obs, effect, damage, from, &mut marks));
            }
            _ => {}
        }
    }
    (lines, marks)
}

fn limited<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    card: &str,
    affected: Affects<L>,
    damage: DamageEffect<L>,
    marks: &mut Bitboard<L::Slot>,
) -> Option<WaitingDamage> {
    let s = obs.shown();
    let target = affected.as_object().filter(|&r| creature(obs, r))?;
    let (protected, to) = if let Some(on) = damage.protected() {
        // CR 614.9. A permanent that left or can no longer take damage is
        // not covered, even if another permanent now occupies its slot.
        if !present(obs, on) {
            return None;
        }
        let types = obs.derived(on.slot).types;
        if ![Types::CREATURE, Types::PLANESWALKER, Types::BATTLE]
            .into_iter()
            .any(|kind| types.contains(kind))
        {
            return None;
        }
        marks.insert(on.slot);
        (
            Some(TargetRef::Object {
                slot: ObjectId::of(on.slot),
            }),
            permanent_name(t, obs, on),
        )
    } else {
        let player = damage
            .covered_player()
            .filter(|&p| s.players().contains(p))?;
        recipient(t, obs, Some(Affects::Player(player)))
    };
    marks.insert(target.slot);
    Some(WaitingDamage {
        source: Some(ObjectId::of(target.slot)),
        protected,
        line: Msg::hud_inspector_damage_limited(
            card,
            i64::from(damage.remaining()),
            to,
            permanent_name(t, obs, target),
        ),
    })
}

fn from_source<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    effect: &ContinuousEffect<L>,
    damage: DamageEffect<L>,
    from: ObjectRef<L>,
    marks: &mut Bitboard<L::Slot>,
) -> Option<WaitingDamage> {
    let s = obs.shown();
    let card = t.def(effect.source).name;
    let face = t.def(effect.source).face(damage.face);
    let ability = match damage.ability {
        Some(ix) => Some(face.ability(ix)),
        None => face
            .abilities
            .iter()
            .find(|a| a.kind() == AbilityKind::Spell),
    };
    let (matching, rewrite) = ability?.damage_change_at(damage.part())?;
    if matches!(rewrite, Rewrite::DealtTo(_))
        && matches!(matching.to, Some(Recipients::Players(Players::You)))
        && s.players().contains(damage.controller)
        && let Some(target) = effect.affected.as_object().filter(|&r| creature(obs, r))
    {
        let (_, by) = public_source(t, obs, from);
        let (protected, to) = recipient(t, obs, Some(Affects::Player(damage.controller)));
        marks.insert(target.slot);
        return Some(WaitingDamage {
            source: Some(ObjectId::of(target.slot)),
            protected,
            line: Msg::hud_inspector_damage_attacker(card, by, to, permanent_name(t, obs, target)),
        });
    }
    if let Rewrite::RedirectNextToController {
        choose_source: true,
    }
    | Rewrite::AlsoDealtToController = rewrite
    {
        let (source, by) = public_source(t, obs, from);
        let controller = (s.is_current(from).then(|| obs.controller(from.slot)))
            .or_else(|| s.last_known(from).map(|row| row.derived.controller))?;
        let (_, target) = recipient(t, obs, Some(Affects::Player(controller)));
        let to_you = matching.to.map(|_| Affects::Player(damage.controller));
        let (protected, to) = recipient(t, obs, to_you);
        let line = if rewrite == Rewrite::AlsoDealtToController {
            Msg::hud_inspector_damage_also(card, by, to, target)
        } else {
            Msg::hud_inspector_damage_redirect(card, by, to, target)
        };
        return Some(WaitingDamage {
            source,
            protected,
            line,
        });
    }
    if !matches!(
        rewrite,
        Rewrite::RedirectAllFrom { .. }
            | Rewrite::RedirectNext {
                choose_source: true,
                ..
            }
            | Rewrite::RedirectNextEvent {
                choose_source: true,
                ..
            }
    ) {
        return None;
    }
    let (source, by) = public_source(t, obs, from);
    let affected = damage
        .protected()
        .map(|r| Affects::Object {
            slot: r.slot,
            incarnation: r.incarnation,
        })
        .or_else(|| matching.to.map(|_| Affects::Player(damage.controller)));
    let (protected, to) = recipient(t, obs, affected);
    let (_, target) = recipient(t, obs, Some(effect.affected));
    let line = Msg::hud_inspector_damage_redirect(card, by, to, target);
    Some(WaitingDamage {
        source,
        protected,
        line,
    })
}

fn present<L: Layout>(obs: Observation<'_, L>, r: ObjectRef<L>) -> bool {
    obs.shown().is_current(r) && obs.object(r.slot).on_battlefield()
}

fn creature<L: Layout>(obs: Observation<'_, L>, r: ObjectRef<L>) -> bool {
    present(obs, r) && obs.derived(r.slot).types.contains(Types::CREATURE)
}

/// A face-down permanent has no public name (CR 708.2), even for its controller's line.
fn permanent_name<L: Layout>(t: &GameTable, obs: Observation<'_, L>, r: ObjectRef<L>) -> Msg {
    if obs.object(r.slot).face().is_face_down() {
        return Msg::hud_inspector_damage_unnamed();
    }
    name(t, obs, r.slot).map_or_else(Msg::hud_inspector_damage_unnamed, Msg::literal)
}

/// A slot can hold an unrelated new object (CR 400.7). Never follow it into a hidden zone,
/// even for a viewer who knows the card there.
fn public_source<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    from: ObjectRef<L>,
) -> (Option<ObjectId>, Msg) {
    let s = obs.shown();
    let object = s.object(from.slot);
    if s.is_current(from)
        && matches!(
            object.zone(),
            Zone::Battlefield | Zone::Stack | Zone::Command | Zone::Graveyard | Zone::Exile
        )
        && !object.face().is_face_down()
    {
        return (
            Some(ObjectId::of(from.slot)),
            name(t, obs, from.slot).map_or_else(Msg::hud_inspector_damage_previous, Msg::literal),
        );
    }
    let old = s
        .last_known(from)
        .filter(|row| row.was_permanent())
        .map(|row| row.copiable.name(t))
        .filter(|name| !name.is_empty());
    (
        None,
        old.map_or_else(Msg::hud_inspector_damage_previous, Msg::literal),
    )
}

fn recipient<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    affected: Option<Affects<L>>,
) -> (Option<TargetRef>, Msg) {
    if let Some(Affects::Player(seat)) = affected {
        let player = side(obs, seat);
        let label = match player {
            Side::YOU => Msg::hud_inspector_damage_you(),
            _ if obs.shown().seated().count() == 2 => Msg::hud_inspector_damage_opponent(),
            _ => Msg::hud_shortcut_seat(i64::try_from(player.index()).unwrap_or(i64::MAX)),
        };
        (Some(TargetRef::Player { player }), label)
    } else if let Some(object) = affected.and_then(Affects::as_object) {
        let (slot, label) = public_source(t, obs, object);
        (slot.map(|slot| TargetRef::Object { slot }), label)
    } else {
        (None, Msg::hud_inspector_damage_any())
    }
}
