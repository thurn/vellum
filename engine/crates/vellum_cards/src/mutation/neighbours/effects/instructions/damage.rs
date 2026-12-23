//! Neighbouring values of damage and prevention instructions.

use vellum_card::{Amount, Effect, Filter, Players, PreventSide, Prevention, Recipients};

use super::super::super::leak;
use super::super::super::operands::{self, objects_in, recipient_players};
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;
use super::{Kind, Neighbours, amounts, objects_of, players};

pub(super) fn dealing(to: Recipients, amount: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Amount::Divided { spec, total } = amount {
        // The distribution and both recipients must name the same spec.
        // Changing just one reference fails the divided-target check.
        if let Recipients::Both(player, _) = to {
            operands::fixed_player(player);
        }
        if let Recipients::Both(_, objects) | Recipients::Permanents(objects) = to {
            operands::fixed_object(objects);
        }
        let (full, more) = match total {
            vellum_card::DividedTotal::Fixed(n) => (Amount::Fixed(n), Amount::Fixed(n + 1)),
            vellum_card::DividedTotal::X => (Amount::X, Amount::Plus(1, &Amount::X)),
        };
        let to = match super::super::super::targets::targets()
            .get(spec.index())
            .map(|t| t.kind)
        {
            Some(vellum_card::TargetKind::Permanent) => {
                Recipients::Permanents(vellum_card::Objects::Target(spec))
            }
            Some(vellum_card::TargetKind::Player) => Recipients::Players(Players::Target(spec)),
            _ => Recipients::target(spec),
        };
        let all_each = Effect::DealDamage { to, amount: full };
        add(
            Kind::DamageRecipients,
            "all damage to each target".to_owned(),
            all_each,
        );
        let more_each = Effect::DealDamage { to, amount: more };
        let count = usize::from(accepted(more_each));
        super::super::super::noted("Amount", &amount, count);
        add(Kind::Amount, format!("{more:?} to each target"), more_each);
        return;
    }
    for (name, to) in recipients(to, operands::recipients, |to| Effect::DealDamage {
        to,
        amount,
    }) {
        add(
            Kind::DamageRecipients,
            name,
            Effect::DealDamage { to, amount },
        );
    }
    for (name, amount) in amounts(amount) {
        add(Kind::Amount, name, Effect::DealDamage { to, amount });
    }
}

pub(super) fn preventing(
    to: Recipients,
    prevention: Prevention,
    from: Option<&'static Filter>,
    side: PreventSide,
    combat_only: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let prevent = |to, prevention, from, side, combat_only| Effect::PreventDamage {
        to,
        prevention,
        from,
        side,
        combat_only,
    };
    for (name, to) in recipients(to, shielded, |to| {
        prevent(to, prevention, from, side, combat_only)
    }) {
        if side == PreventSide::To || matches!(to, Recipients::Permanents(_)) {
            add(
                Kind::DamageRecipients,
                name,
                prevent(to, prevention, from, side, combat_only),
            );
        }
    }
    let preventions = match prevention {
        Prevention::All => vec![("the next time".to_owned(), Prevention::NextTime)],
        Prevention::NextTime => vec![("the next 1".to_owned(), Prevention::Next(1))],
        Prevention::Next(n) => {
            let mut near = vec![
                ("the next time".to_owned(), Prevention::NextTime),
                (format!("the next {}", n + 1), Prevention::Next(n + 1)),
            ];
            if n > 1 {
                near.push((format!("the next {}", n - 1), Prevention::Next(n - 1)));
            }
            near
        }
    };
    for (name, prevention) in preventions {
        add(
            Kind::Prevention,
            name,
            prevent(to, prevention, from, side, combat_only),
        );
    }
    if prevention == Prevention::All {
        if side == PreventSide::ToAndBy {
            for (name, side) in [
                ("damage dealt to".to_owned(), PreventSide::To),
                ("damage dealt by".to_owned(), PreventSide::By),
            ] {
                add(
                    Kind::Prevention,
                    name,
                    prevent(to, prevention, from, side, combat_only),
                );
            }
        }
        if combat_only {
            add(
                Kind::Prevention,
                "combat and noncombat damage".to_owned(),
                prevent(to, prevention, from, side, false),
            );
        }
    }
    if let Some(from_filter) = from {
        add(
            Kind::PreventionSource,
            "from any source".to_owned(),
            prevent(to, prevention, None, side, combat_only),
        );
        for (name, changed) in filters_matching(*from_filter, Scope::Battlefield, &|f| {
            accepted(prevent(to, prevention, Some(leak(f)), side, combat_only))
        }) {
            add(
                Kind::PreventionSource,
                name,
                prevent(to, prevention, Some(leak(changed)), side, combat_only),
            );
        }
    }
}

/// Giving both players a shield would still protect the player targeted. Move that
/// protection to an opponent instead, so a shield cast on yourself no longer protects you.
fn shielded(who: Players) -> Neighbours<Players> {
    if matches!(who, Players::Target(_)) {
        operands::alternative(who, Players::EachOpponent)
    } else {
        players(who)
    }
}

/// The neighbours of who is dealt damage: other players or objects, and for both, only the
/// players or only the permanents of the two.
fn recipients(
    to: Recipients,
    alternatives: fn(Players) -> Neighbours<Players>,
    build: impl Fn(Recipients) -> Effect,
) -> Neighbours<Recipients> {
    let mut out = recipient_players(to, alternatives);
    match to {
        Recipients::Players(_) => {}
        Recipients::Permanents(o) => out.extend(
            objects_in(o, &|o| build(Recipients::Permanents(o)))
                .into_iter()
                .map(|(n, o)| (n, Recipients::Permanents(o))),
        ),
        Recipients::Both(p, o) => {
            out.extend([
                ("only players".to_owned(), Recipients::Players(p)),
                ("only permanents".to_owned(), Recipients::Permanents(o)),
            ]);
            out.extend(
                objects_in(o, &|o| build(Recipients::Both(p, o)))
                    .into_iter()
                    .map(|(n, o)| (n, Recipients::Both(p, o))),
            );
        }
    }
    out
}

pub(super) fn from_objects(
    from: vellum_card::Objects,
    to: &'static Recipients,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    objects_of(
        from,
        |from| Effect::DealDamageFrom { from, to, amount },
        add,
    );
    for (name, to) in recipients(*to, operands::recipients, |to| Effect::DealDamageFrom {
        from,
        to: leak(to),
        amount,
    }) {
        add(
            Kind::DamageRecipients,
            name,
            Effect::DealDamageFrom {
                from,
                to: leak(to),
                amount,
            },
        );
    }
    for (name, amount) in amounts(amount) {
        add(
            Kind::Amount,
            name,
            Effect::DealDamageFrom { from, to, amount },
        );
    }
}
