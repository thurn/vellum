//! Neighbouring values of instructions that put objects onto the battlefield.

use vellum_card::{Effect, Players, PutOnto};

use super::super::super::operands::{counters, single};
use super::{Kind, LINKED, leak, objects_in};

pub(super) fn put_onto(onto: &'static PutOnto, add: &mut impl FnMut(Kind, String, Effect)) {
    let mut put = |kind, name: String, changed: PutOnto| {
        add(kind, name, Effect::PutOntoBattlefield(leak(changed)));
    };
    let onto_with = |objects| Effect::PutOntoBattlefield(leak(PutOnto { objects, ..*onto }));
    for (name, objects) in objects_in(onto.objects, &onto_with) {
        put(Kind::EffectObjects, name, PutOnto { objects, ..*onto });
    }
    match onto.under {
        Some(player) => {
            put(
                Kind::PutController,
                "under owners".to_owned(),
                PutOnto {
                    under: None,
                    ..*onto
                },
            );
            for (name, player) in single(player) {
                put(
                    Kind::PutController,
                    name,
                    PutOnto {
                        under: Some(player),
                        ..*onto
                    },
                );
            }
        }
        None => put(
            Kind::PutController,
            "under Players::You".to_owned(),
            PutOnto {
                under: Some(Players::You),
                ..*onto
            },
        ),
    }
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
