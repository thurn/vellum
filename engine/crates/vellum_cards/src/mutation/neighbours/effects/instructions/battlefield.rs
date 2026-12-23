//! Neighbouring values of instructions that put objects onto the battlefield.

use vellum_card::{Effect, Players, PutOnto};

use super::super::super::operands::{counters, single_in};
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
        None => add(
            Kind::PutController,
            "under Players::You".to_owned(),
            Effect::PutOntoBattlefield(leak(PutOnto {
                under: Some(Players::You),
                ..*onto
            })),
        ),
    }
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
    if let Some((kind, count)) = onto.counters {
        for (name, kind) in counters(kind) {
            put(
                Kind::PlacedCounter,
                name,
                PutOnto {
                    counters: Some((kind, count)),
                    ..*onto
                },
            );
        }
    }
}
