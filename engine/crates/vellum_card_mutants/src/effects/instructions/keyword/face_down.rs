//! Neighbours of the instructions that return cards to the battlefield face down.

use vellum_card::prelude::{onto_battlefield_under, put_onto_battlefield};
use vellum_card::{Effect, KeywordEffect, PutOnto};

use super::super::super::super::operands::{objects_in, single_in};
use super::super::super::super::{Kind, leak};

#[allow(
    clippy::too_many_lines,
    reason = "one arm for each instruction that puts cards down"
)]
pub(super) fn returns_face_down(
    effect: &'static KeywordEffect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    match *effect {
        KeywordEffect::ReturnFaceDown(objects) => {
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(objects),
            );
            let down = |o| Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(o)));
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        KeywordEffect::ReturnFaceDownUnder(objects, under) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownUnder(objects, under)))
            };
            add(
                Kind::PutController,
                "under owners".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(objects))),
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
        KeywordEffect::ReturnFaceDownTappedAs(objects, under, way) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownTappedAs(
                    objects, under, way,
                )))
            };
            add(
                Kind::Keyword,
                "return untapped as a plain 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownUnder(objects, under))),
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
        KeywordEffect::PutFaceDownWithNotedName { objects, way } => {
            add(
                Kind::Keyword,
                "put as a plain 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownUnder(
                    objects,
                    vellum_card::Players::You,
                ))),
            );
            let down = |objects| {
                Effect::Keyword(leak(KeywordEffect::PutFaceDownWithNotedName {
                    objects,
                    way,
                }))
            };
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        KeywordEffect::ReturnFaceDownLand { cards, subtype } => {
            add(
                Kind::Keyword,
                "return face down as 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(cards))),
            );
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(cards),
            );
            let down = |o| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownLand {
                    cards: o,
                    subtype,
                }))
            };
            for (name, objects) in objects_in(cards, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        _ => unreachable!("an instruction that returns cards face down"),
    }
}
