//! Instruction-level player, object, and counter operand helpers split out of `operands.rs`.

use vellum_card::{Amount, Effect, Objects, Players, Zone};

use super::super::{Kind, Neighbours, here, leak};
use super::{amounts_matching, chooser, objects_in, recipients, single_in};

/// Instructions whose other operands are mutated separately. A search of several zones
/// names both the person searching and the owner of the zones, even when they are the same.
pub(in super::super) fn instruction_players(
    effect: Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    fn actor(effect: &mut Effect) -> Option<&mut Players> {
        match effect {
            Effect::Unless { player, .. }
            | Effect::Choose { player, .. }
            | Effect::ChooseValue { player, .. }
            | Effect::ChooseCards { player, .. }
            | Effect::Search { player, .. }
            | Effect::SearchZones {
                searcher: player, ..
            }
            | Effect::Fateseal { player, .. }
            | Effect::ExileUntil { player, .. }
            | Effect::RevealUntil { player, .. }
            | Effect::RevealUntilCounted { player, .. }
            | Effect::Discover { player, .. }
            | Effect::CreateCopies { player, .. }
            | Effect::PermitCast { player, .. }
            | Effect::PermitCastFreeFor { player, .. }
            | Effect::MayCast { player, .. }
            | Effect::UntapUpTo { player, .. }
            | Effect::GetEmblem { player, .. } => Some(player),
            _ => None,
        }
    }

    if let Effect::SearchZones { owner, .. } = effect {
        for (name, other) in chooser(*owner) {
            let mut changed = effect;
            if let Effect::SearchZones { owner, .. } = &mut changed {
                *owner = leak(other);
            }
            add(Kind::EffectPlayers, format!("owner {name}"), changed);
        }
    }

    let mut changed = effect;
    let Some(&mut who) = actor(&mut changed) else {
        return;
    };
    let build = |player| {
        let mut changed = effect;
        *actor(&mut changed).expect("same instruction") = player;
        changed
    };
    if matches!(
        effect,
        Effect::MayCast { .. }
            | Effect::ExileUntil { .. }
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::Discover { .. }
    ) {
        for (name, wrapped) in single_in(who, build) {
            add(Kind::EffectPlayers, name, wrapped);
        }
        return;
    }
    let alternatives = match effect {
        // The source's controller replaces the usual "you" alternative.
        // This also tests which object supplies the controller.
        _ if let Players::ControllerOf(target @ Objects::Target(_)) = who => {
            here("Players", &who, controllers(target, &build))
        }
        Effect::Choose {
            player: Players::ThatPlayer,
            among:
                Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    ..
                },
            ..
        } => recipients(who),
        _ => chooser(who),
    };
    for (name, other) in alternatives {
        add(Kind::EffectPlayers, name, build(other));
    }
}

/// Change only the object whose controller acts, keeping the controller relation.
fn controllers(target: Objects, build: &dyn Fn(Players) -> Effect) -> Neighbours<Players> {
    objects_in(target, &|o| build(Players::ControllerOf(o)))
        .into_iter()
        .map(|(name, o)| (format!("controller of {name}"), Players::ControllerOf(o)))
        .collect()
}

/// The neighbours of an instruction of a player and an amount.
pub(in super::super) fn player_count(
    player: Players,
    count: Amount,
    build: impl Fn(Players, Amount) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let mut others = recipients(player);
    if let Players::ControllerOf(target @ Objects::Target(_)) = player {
        others.extend(controllers(target, &|p| build(p, count)));
    }
    for (name, player) in others {
        add(Kind::EffectPlayers, name, build(player, count));
    }
    let counts = if count == Amount::X {
        // Announcing the same X still creates one more token or looks at one more card.
        here(
            "Amount",
            &count,
            vec![("X plus one".to_owned(), Amount::Plus(1, &Amount::X))],
        )
    } else {
        amounts_matching(count, &|n| {
            super::super::effects::accepted(build(player, n))
        })
    };
    for (name, count) in counts {
        add(Kind::Amount, name, build(player, count));
    }
}

/// Neighbours of an instruction whose operand names objects.
pub(in super::super) fn objects_of(
    which: Objects,
    build: impl Fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, which) in objects_in(which, &build) {
        add(Kind::EffectObjects, name, build(which));
    }
}

/// Changes either the objects designated or whether they become prepared.
pub(in super::super) fn preparation(
    objects: Objects,
    prepared: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::EffectCondition,
        "opposite designation".to_owned(),
        Effect::SetPrepared {
            objects,
            prepared: !prepared,
        },
    );
    objects_of(
        objects,
        |objects| Effect::SetPrepared { objects, prepared },
        add,
    );
}

/// "If a spell or ability would cause its controller to gain life" read as any gain of life,
/// whatever causes it.
pub(super) fn any_gain() -> Neighbours<vellum_card::Replaced> {
    let every = vellum_card::Replaced::GainLife(vellum_card::Players::EachPlayer);
    vec![("any gain".to_owned(), every)]
}
