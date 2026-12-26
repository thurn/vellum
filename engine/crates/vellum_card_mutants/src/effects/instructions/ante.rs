//! Neighbours of the instructions of a game played for ante ([`AnteEffect`]).

use vellum_card::{AnteEffect, Effect, KeywordEffect};

use super::super::super::operands::objects_in;
use super::super::super::{Kind, leak};

/// For "ante [objects]", other objects, the graveyard in place of the ante zone and nothing at
/// all. For the return of the others from the ante zone, nothing at all.
pub(super) fn ante(effect: AnteEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        AnteEffect::Ante(objects) => {
            let anted = |o| Effect::Keyword(leak(KeywordEffect::Ante(leak(AnteEffect::Ante(o)))));
            for (name, objects) in objects_in(objects, &anted) {
                add(Kind::EffectObjects, name, anted(objects));
            }
            add(
                Kind::Destination,
                "into the graveyard".to_owned(),
                Effect::PutIntoGraveyard(objects),
            );
            add(Kind::Keyword, "no ante".to_owned(), Effect::NOTHING);
        }
        AnteEffect::ReturnFromAnte { .. } => {
            add(Kind::Keyword, "the ante stays".to_owned(), Effect::NOTHING);
        }
    }
}
