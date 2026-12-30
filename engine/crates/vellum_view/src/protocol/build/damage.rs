//! Public inspector lines for pending effects against a chosen damage source. Each view reads
//! the effects still in the store, so consuming a shield or ending its duration removes its line.

use vellum_card::{AbilityKind, Rewrite};
use vellum_engine::state::{Affects, ObjectRef, Payload, ShieldFilter, ShieldLimit, ShieldScope};
use vellum_engine::{GameTable, Layout, Number as _, Observation, Zone};
use vellum_messages::Msg;
use vellum_protocol::protocol::{ObjectId, Side, TargetRef, WaitingDamage};

use super::{name, side};

pub(super) fn waiting<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Vec<WaitingDamage> {
    let s = obs.shown();
    if !s.has_prevention_shields() && !s.has_damage_effects() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    for effect in s.effects() {
        let card = t.def(effect.source).name;
        match effect.payload {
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
                    ShieldLimit::NextTime => Msg::hud_inspector_damage_next(card, by, to),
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
            Payload::Damage(damage) if let Some(from) = damage.from() => {
                // The effect is stored on the new recipient. Only a redirection that asks
                // for its source has a choice to show.
                let face = t.def(effect.source).face(damage.face);
                let ability = match damage.ability {
                    Some(ix) => Some(face.ability(ix)),
                    None => face
                        .abilities
                        .iter()
                        .find(|a| a.kind() == AbilityKind::Spell),
                };
                let Some((
                    matching,
                    Rewrite::RedirectAllFrom { .. }
                    | Rewrite::RedirectNext {
                        choose_source: true,
                        ..
                    }
                    | Rewrite::RedirectNextEvent {
                        choose_source: true,
                        ..
                    },
                )) = ability.and_then(|a| a.damage_change_at(damage.part()))
                else {
                    continue;
                };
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
                lines.push(WaitingDamage {
                    source,
                    protected,
                    line,
                });
            }
            _ => {}
        }
    }
    lines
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
