//! What the faces of a game's cards ask as their spells become cast.
//!
//! Implements: none. It lists what the cards read, and the trackers record it.

use vellum_card::{Amount, CardDef, Condition, FaceIx, Node};

use super::super::super::TableError;
use crate::rule_changes::Unchecked;
use crate::trackers::{AS_CAST_QUESTIONS, AsCast, AskedAsCast};

/// Each question a face of `defs` asks as its spell becomes cast ([`AskedAsCast`]), once for each
/// face. No game is played with a face that asks more than its spell has bits for
/// ([`AS_CAST_QUESTIONS`]).
pub(super) fn questions_as_cast(defs: &[&CardDef]) -> Result<Vec<AsCast>, TableError> {
    let mut asked: Vec<AsCast> = Vec::new();
    for (card, def) in defs.iter().enumerate() {
        for (face, at) in def.faces.iter().zip(0..) {
            let first = asked.len();
            for ability in face.abilities {
                ability.walk(&mut |node| {
                    let question = if let Node::Condition(&Condition::AsCast(condition)) = node {
                        AskedAsCast::Held(condition)
                    } else if let Node::Amount(&Amount::AsCast(amount)) = node {
                        AskedAsCast::Amount(amount)
                    } else {
                        return;
                    };
                    if !(asked[first..].iter()).any(|other| other.question == question) {
                        asked.push(AsCast {
                            card,
                            face: FaceIx::of_index(at),
                            question,
                        });
                    }
                });
            }
            if asked.len() - first > AS_CAST_QUESTIONS {
                return Err(TableError::Rule {
                    card: def.name,
                    unchecked: Unchecked::Rules,
                });
            }
        }
    }
    Ok(asked)
}
