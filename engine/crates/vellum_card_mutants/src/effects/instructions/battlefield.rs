//! Neighbouring values of instructions that put objects onto the battlefield.

use vellum_card::{
    Amount, CounterKind, Effect, Filter, Objects, Players, PutOnto, assimilated_onto,
};

use super::super::super::operands::{counters, single_in};
use super::super::super::targets::{Scope, filters_in};
use super::{Kind, LINKED, leak, objects_in};

pub(super) fn put_onto(onto: &'static PutOnto, add: &mut impl FnMut(Kind, String, Effect)) {
    let onto_with = |objects| Effect::PutOntoBattlefield(leak(PutOnto { objects, ..*onto }));
    for (name, objects) in objects_in(onto.objects, &onto_with) {
        add(
            Kind::EffectObjects,
            name,
            Effect::PutOntoBattlefield(leak(PutOnto { objects, ..*onto })),
        );
    }
    controllers(onto, add);
    let mut put = |kind, name: String, changed: PutOnto| {
        add(kind, name, Effect::PutOntoBattlefield(leak(changed)));
    };
    put(
        Kind::PutTapped,
        format!("tapped {}", !onto.tapped),
        PutOnto {
            tapped: !onto.tapped,
            ..*onto
        },
    );
    put(
        Kind::PutLink,
        format!("{LINKED}{}", !onto.linked),
        PutOnto {
            linked: !onto.linked,
            ..*onto
        },
    );
    // "It's a Skeleton ... and has no abilities": each change left out.
    for skipped in 0..onto.changed.len() {
        let mut kept = onto.changed.to_vec();
        kept.remove(skipped);
        put(
            Kind::PutLink,
            format!("entering unchanged by {:?}", onto.changed[skipped]),
            PutOnto {
                changed: kept.leak(),
                ..*onto
            },
        );
    }
    if onto.attacking_if.is_some() {
        put(
            Kind::PutTapped,
            "whatever card it is".to_owned(),
            PutOnto {
                attacking_if: None,
                ..*onto
            },
        );
    }
    if onto.counters_if.is_some() {
        put(
            Kind::PlacedCounter,
            "with its counters whatever it is".to_owned(),
            PutOnto {
                counters_if: None,
                ..*onto
            },
        );
    }
    arrival_counters(onto, &mut put);
}

/// Another kind in the place of each counter it enters with, each of several left out, and as
/// many in the place of one fewer.
fn arrival_counters(onto: &'static PutOnto, put: &mut impl FnMut(Kind, String, PutOnto)) {
    for (i, &(kind, count)) in onto.counters.iter().enumerate() {
        for (name, other) in counters(kind) {
            let mut changed = onto.counters.to_vec();
            changed[i] = (other, count);
            put(Kind::PlacedCounter, name, with_counters(onto, changed));
        }
        // "With one fewer revival counter on it": with as many as it had.
        if let Amount::Difference(&all, _) = count {
            let mut changed = onto.counters.to_vec();
            changed[i] = (kind, all);
            let name = format!("as many {} counters", kind.name());
            put(Kind::PlacedCounter, name, with_counters(onto, changed));
        }
        if onto.counters.len() > 1 {
            let mut fewer = onto.counters.to_vec();
            fewer.remove(i);
            let name = format!("no {} counter", kind.name());
            put(Kind::PlacedCounter, name, with_counters(onto, fewer));
        }
    }
}

/// Neighbours of whose control the objects enter under.
fn controllers(onto: &'static PutOnto, add: &mut impl FnMut(Kind, String, Effect)) {
    match onto.under {
        Some(player) => {
            add(
                Kind::PutController,
                "under owners".to_owned(),
                Effect::PutOntoBattlefield(leak(PutOnto {
                    under: None,
                    ..*onto
                })),
            );
            for (name, changed) in single_in(player, |p| {
                Effect::PutOntoBattlefield(leak(PutOnto {
                    under: Some(p),
                    ..*onto
                }))
            }) {
                add(Kind::PutController, name, changed);
            }
        }
        // A card chosen from your hand already enters under your control.
        None if onto.objects == vellum_card::Objects::Those
            && matches!(
                super::super::before(),
                Some(vellum_card::Objects::InZoneOf {
                    zone: vellum_card::Zone::Hand,
                    players: Players::You,
                    ..
                })
            ) => {}
        // The player who activates an ability of a card in their hand owns the card, so ninjutsu
        // puts it onto the battlefield under its owner's control and under theirs alike.
        None if onto.objects == vellum_card::Objects::This
            && super::super::super::operands::works_only_from_hand() => {}
        None => add(
            Kind::PutController,
            "under Players::You".to_owned(),
            Effect::PutOntoBattlefield(leak(PutOnto {
                under: Some(Players::You),
                ..*onto
            })),
        ),
    }
}

/// The neighbours of `put`, still attached to a permanent `host` accepts, those of `host`, and
/// the card entering attached to nothing the effect says.
pub(super) fn put_attached(
    put: &'static PutOnto,
    host: &'static Filter,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    put_onto(put, &mut |kind, name, changed| {
        if let Effect::PutOntoBattlefield(put) = changed {
            add(kind, name, Effect::PutOntoAttached { put, host });
        }
    });
    for (name, changed) in filters_in(*host, Scope::Battlefield) {
        let host = leak(changed);
        add(
            Kind::PutLink,
            format!("attached to {name}"),
            Effect::PutOntoAttached { put, host },
        );
    }
    let name = "attached to nothing it says".to_owned();
    add(Kind::PutLink, name, Effect::PutOntoBattlefield(put));
}

/// `onto` with `counters` in the place of its own.
fn with_counters(onto: &PutOnto, counters: Vec<(CounterKind, Amount)>) -> PutOnto {
    PutOnto {
        counters: Vec::leak(counters),
        ..*onto
    }
}

/// Assimilating other objects, and putting a card onto the battlefield without the counter or
/// without what it becomes.
pub(super) fn assimilate(which: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, other) in objects_in(which, &Effect::Assimilate) {
        add(Kind::EffectObjects, name, Effect::Assimilate(other));
    }
    let onto = assimilated_onto(which);
    let uncounted = PutOnto {
        counters: &[],
        ..onto
    };
    let unchanged = PutOnto {
        changed: &[],
        ..onto
    };
    for (name, put) in [
        ("assimilated without a counter", uncounted),
        ("put onto the battlefield as it is", unchanged),
    ] {
        let put = Effect::PutOntoBattlefield(leak(put));
        add(Kind::Keyword, name.to_owned(), put);
    }
}
