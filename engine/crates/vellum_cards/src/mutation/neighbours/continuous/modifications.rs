//! Neighbours of [`Modification`]s in continuous effects.

use vellum_card::{ChosenKind, Modification};

use super::super::{Neighbours, costs, leak, operands};

pub(super) fn modifications_of(modification: Modification) -> Neighbours<Modification> {
    use Modification as M;
    let mut out = Vec::new();
    let mut add = |m| out.push((format!("{m:?}"), m));
    match modification {
        M::AddTypes(types) | M::RemoveTypes(types) => add(M::SetTypes(types)),
        M::SetTypes(types) => add(M::AddTypes(types)),
        M::AddSubtypeWord(word) => add(M::SetSubtypeWord(word)),
        M::SetSubtypeWord(word) => add(M::AddSubtypeWord(word)),
        M::AddColorWords(words) => add(M::SetColorWords(words)),
        M::SetColorWords(words) => add(M::AddColorWords(words)),
        M::Chosen {
            kind: kind @ (ChosenKind::Color | ChosenKind::BasicLandType),
            set,
        } => add(M::Chosen { kind, set: !set }),
        // A loss beside a "can't have" of the same keywords does nothing, so only this one moves.
        M::CantHaveKeywords(keywords) => add(M::LoseKeywords(keywords)),
        M::ModifyPt(p, t) => {
            for p in costs::signed(p) {
                add(M::ModifyPt(p, t));
            }
            for t in costs::signed(t) {
                add(M::ModifyPt(p, t));
            }
        }
        M::DefinePt { power, toughness } => {
            if let Some(p) = power {
                for (_, p) in operands::amounts(*p) {
                    add(M::DefinePt {
                        power: Some(leak(p)),
                        toughness,
                    });
                }
            }
            if let Some(t) = toughness {
                for (_, t) in operands::amounts(*t) {
                    add(M::DefinePt {
                        power,
                        toughness: Some(leak(t)),
                    });
                }
            }
        }
        M::SetBasePt(p, t) => {
            for (_, p) in operands::amounts(*p) {
                add(M::SetBasePt(leak(p), t));
            }
            for (_, t) in operands::amounts(*t) {
                add(M::SetBasePt(p, leak(t)));
            }
        }
        _ => {}
    }
    out
}
