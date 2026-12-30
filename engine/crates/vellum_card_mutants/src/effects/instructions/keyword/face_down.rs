//! Neighbours of the instructions about cards and permanents face down ([`FaceDownEffect`]).

use vellum_card::prelude::{onto_battlefield_under, put_onto_battlefield};
use vellum_card::{Effect, FaceDownEffect, KeywordEffect, Players, PutOnto};

use super::super::super::super::operands::{objects_in, single_in};
use super::super::super::super::{Kind, leak};
use super::given::{exile_face_down, exiles_face_down};

#[allow(
    clippy::too_many_lines,
    reason = "one arm for each instruction that puts cards down"
)]
pub(super) fn returns_face_down(
    effect: FaceDownEffect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    match effect {
        FaceDownEffect::ReturnFaceDown(objects) => {
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(objects),
            );
            let down = |o| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDown(o),
                )))
            };
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        FaceDownEffect::ReturnFaceDownUnder(objects, under) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDownUnder(objects, under),
                )))
            };
            add(
                Kind::PutController,
                "under owners".to_owned(),
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDown(objects),
                ))),
            );
            for (name, changed) in single_in(under, |under| down(objects, under)) {
                add(Kind::PutController, name, changed);
            }
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                put_onto_battlefield(leak(onto_battlefield_under(objects, under))),
            );
            for (name, objects) in objects_in(objects, &|o| down(o, under)) {
                add(Kind::EffectObjects, name, down(objects, under));
            }
        }
        FaceDownEffect::ReturnFaceDownTappedAs(objects, under, way) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDownTappedAs(objects, under, way),
                )))
            };
            add(
                Kind::Keyword,
                "return untapped as a plain 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDownUnder(objects, under),
                ))),
            );
            for (name, changed) in single_in(under, |under| down(objects, under)) {
                add(Kind::PutController, name, changed);
            }
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                put_onto_battlefield(leak(PutOnto {
                    tapped: true,
                    ..onto_battlefield_under(objects, under)
                })),
            );
            for (name, objects) in objects_in(objects, &|o| down(o, under)) {
                add(Kind::EffectObjects, name, down(objects, under));
            }
        }
        FaceDownEffect::PutFaceDownWithNotedName { objects, way } => {
            add(
                Kind::Keyword,
                "put as a plain 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDownUnder(objects, Players::You),
                ))),
            );
            let down = |objects| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::PutFaceDownWithNotedName { objects, way },
                )))
            };
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        FaceDownEffect::ReturnFaceDownLand { cards, subtype } => {
            add(
                Kind::Keyword,
                "return face down as 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDown(cards),
                ))),
            );
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(cards),
            );
            let down = |o| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::ReturnFaceDownLand { cards: o, subtype },
                )))
            };
            for (name, objects) in objects_in(cards, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        _ => unreachable!("an instruction that returns cards face down"),
    }
}

/// The neighbours of each [`FaceDownEffect`].
pub(super) fn neighbours(effect: FaceDownEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        FaceDownEffect::MayCastCopyWithNotedName => add(
            Kind::Keyword,
            "no copy of the noted card".to_owned(),
            Effect::NOTHING,
        ),
        FaceDownEffect::ExileFaceDown(_)
        | FaceDownEffect::ExileFaceDownLinked(_)
        | FaceDownEffect::ExileFaceDownSeenBy { .. }
        | FaceDownEffect::ExileFaceDownLinkedSeenBy { .. } => exiles_face_down(effect, add),
        FaceDownEffect::CloakShuffled(objects) => {
            // Cloaked with no shuffle, so that every player still knows which is which.
            let cloak = vellum_card::Manifest {
                player: Players::You,
                cards: objects,
                way: vellum_card::FaceDownWay::Cloak,
            };
            add(
                Kind::Keyword,
                "cloak in place".to_owned(),
                Effect::Manifest(cloak),
            );
            exile_face_down(
                objects,
                |it| KeywordEffect::FaceDown(FaceDownEffect::CloakShuffled(it)),
                Effect::Exile,
                add,
            );
        }
        FaceDownEffect::ManifestShuffled(objects) => {
            // Manifested with no shuffle, so that every player still knows which is which.
            let manifest = vellum_card::Manifest {
                player: Players::You,
                cards: objects,
                way: vellum_card::FaceDownWay::Manifest,
            };
            add(
                Kind::Keyword,
                "manifest in place".to_owned(),
                Effect::Manifest(manifest),
            );
            exile_face_down(
                objects,
                |it| KeywordEffect::FaceDown(FaceDownEffect::ManifestShuffled(it)),
                Effect::Exile,
                add,
            );
        }
        FaceDownEffect::CloakShuffledTapped(objects) => {
            add(
                Kind::Keyword,
                "enter untapped".to_owned(),
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::CloakShuffled(objects),
                ))),
            );
            exile_face_down(
                objects,
                |it| KeywordEffect::FaceDown(FaceDownEffect::CloakShuffledTapped(it)),
                Effect::Exile,
                add,
            );
        }
        FaceDownEffect::TurnFaceDownAs(objects, way) => {
            add(
                Kind::Keyword,
                "turn face down as a plain 2/2".to_owned(),
                Effect::TurnFaceDown(objects),
            );
            let down = |o| {
                Effect::Keyword(leak(KeywordEffect::FaceDown(
                    FaceDownEffect::TurnFaceDownAs(o, way),
                )))
            };
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        FaceDownEffect::ReturnFaceDown(_)
        | FaceDownEffect::ReturnFaceDownUnder(..)
        | FaceDownEffect::ReturnFaceDownTappedAs(..)
        | FaceDownEffect::PutFaceDownWithNotedName { .. }
        | FaceDownEffect::ReturnFaceDownLand { .. } => returns_face_down(effect, add),
    }
}
