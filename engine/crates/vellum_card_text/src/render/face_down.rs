//! Cards put onto the battlefield face down by an effect that says what they are there, in place
//! of a keyword action: "Put any number of cards from your hand onto the battlefield face down.
//! They're 5/5 artifact creatures."

use super::Ctx;
use crate::effect::{Effect, FaceDownWay, Manifest, Objects, PutOnto};
use crate::prelude::onto_battlefield;

/// The cards chosen just before, put onto the battlefield.
static CHOSEN: PutOnto = onto_battlefield(Objects::Those);

impl Ctx {
    /// A hidden pick of cards and the instruction that puts them onto the battlefield face down,
    /// as one sentence with what they are there. `None` for any other pair, and for cards that
    /// are manifested or cloaked.
    pub(super) fn hidden_put_face_down(
        &mut self,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose { player, prompt, .. },
            &Effect::Manifest(Manifest {
                player: puts,
                cards: Objects::Those,
                way: way @ FaceDownWay::ArtifactCreature5_5,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        if player != puts {
            return None;
        }
        let put = self.hidden_put(choose, &Effect::PutOntoBattlefield(&CHOSEN))?;
        Some(said_face_down(&put, way, prompt.most > 1))
    }

    /// `player` manifests, cloaks or puts `cards` onto the battlefield face down.
    pub(super) fn turned_face_down(&mut self, manifest: Manifest) -> String {
        let Manifest { player, cards, way } = manifest;
        let several = self.is_plural(cards);
        let said = self.clause(player, way.verbs(), |c| c.objects(cards));
        if way.enter_together() {
            said_face_down(&format!("{said} onto the battlefield"), way, several)
        } else {
            said
        }
    }
}

/// `put`, which puts one card or `several` onto the battlefield, with "face down" and a sentence
/// that says what they are there.
fn said_face_down(put: &str, way: FaceDownWay, several: bool) -> String {
    let face = crate::FACE_DOWN_COPY.face(way.face());
    let types = super::words::types(face.types).join(" ");
    let (power, toughness) = (face.power.unwrap_or(0), face.toughness.unwrap_or(0));
    if several {
        format!("{put} face down. They're {power}/{toughness} {types}s")
    } else {
        format!("{put} face down. It's a {power}/{toughness} {types}")
    }
}
