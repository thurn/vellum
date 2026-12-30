//! Cards put onto the battlefield face down by an effect that says what they are there, in place
//! of a keyword action: "Put any number of cards from your hand onto the battlefield face down.
//! They're 5/5 artifact creatures."

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Effect, FaceDownWay, Manifest, Objects, Players, PutOnto};
use crate::filter::Filter;
use crate::ids::Zone;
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
        Some(format!(
            "{put} face down. {}",
            what_it_is(way, prompt.most > 1)
        ))
    }

    /// `player` manifests, cloaks or puts `cards` onto the battlefield face down.
    pub(super) fn turned_face_down(&mut self, manifest: Manifest) -> String {
        let Manifest { player, cards, way } = manifest;
        let several = self.is_plural(cards);
        let said = self.clause(player, way.verbs(), |c| {
            c.all_put_away(cards).unwrap_or_else(|| c.objects(cards))
        });
        if !way.enter_together() {
            return said;
        }
        let put = format!("{said} onto the battlefield face down");
        match way {
            // Cards that may be other players' say whose the permanents are.
            FaceDownWay::TypedArtifactCreature(_) | FaceDownWay::TypedCreature(_) => {
                let whose = self.possessive(player);
                format!("{put} under {whose} control. {}", what_it_is(way, several))
            }
            FaceDownWay::Manifest
            | FaceDownWay::Cloak
            | FaceDownWay::ArtifactCreature5_5
            | FaceDownWay::CreatureWithAbilities(_) => {
                format!("{put}. {}", what_it_is(way, several))
            }
        }
    }

    /// "All creature cards exiled with this enchantment" and "all creature cards milled this way".
    /// `None` for any other cards.
    fn all_put_away(&mut self, cards: Objects) -> Option<String> {
        let Objects::Matching(&among, filter) = cards else {
            return None;
        };
        let which = match among {
            Objects::ExiledWithThis => format!("exiled with {}", self.this),
            Objects::Milled => "milled this way".to_owned(),
            _ => return None,
        };
        let kind = Kind::Card(None);
        Some(format!(
            "all {} {which}",
            self.noun(filter, kind).plural(kind)
        ))
    }

    /// "Target player mills two cards, then exiles their graveyard", where another ability of the
    /// same object finds the cards exiled.
    pub(super) fn mill_then_exile_graveyard(
        &mut self,
        mill: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Mill {
                player: player @ Players::Target(_),
                count,
            },
            &Effect::ExileLinked(Objects::InZoneOf {
                zone: Zone::Graveyard,
                players,
                filter: Filter::Any,
            }),
        ) = (mill, next)
        else {
            return None;
        };
        (*players == player).then(|| {
            let mills = self.cards(player, ("mill", "mills"), count);
            format!("{mills}, then exiles their graveyard")
        })
    }

    /// "Note the name of [card] and put it onto the battlefield face down" with the sentence that
    /// says what it is there, its abilities in quotation marks.
    pub(super) fn put_down_noting_name(
        &mut self,
        objects: Objects,
        way: FaceDownWay,
    ) -> Vec<String> {
        let what = self.objects(objects);
        let put = format!("note the name of {what} and put it onto the battlefield face down");
        let face = crate::FACE_DOWN_COPY.face(way.face());
        let this = std::mem::replace(&mut self.this, super::THIS_CREATURE.to_owned());
        let abilities: Vec<String> = (face.abilities.iter())
            .map(|ability| self.quoted(ability))
            .collect();
        self.this = this;
        // A quoted ability that another follows ends with no period of its own.
        let with = abilities.join(" and ").replace(".\" and ", "\" and ");
        vec![put, format!("{} with {with}", what_it_is(way, false))]
    }

    /// "Turn [permanents] face down" with the sentence that says what they are then.
    pub(super) fn turned_down_as(&mut self, objects: Objects, way: FaceDownWay) -> String {
        let several = self.is_plural(objects);
        let turned = self.acts(("turn", "turns"), objects, " face down");
        format!("{turned}. {}", what_it_is(way, several))
    }

    /// "Return [cards] to the battlefield under [player's] control face down and tapped", with
    /// the sentence that says what they are.
    pub(super) fn returned_down_tapped(
        &mut self,
        objects: Objects,
        under: Players,
        way: FaceDownWay,
    ) -> String {
        let what = self.objects(objects);
        let several = self.is_plural(objects);
        let whose = self.possessive(under);
        format!(
            "return {what} to the battlefield under {whose} control face down and tapped. {}",
            what_it_is(way, several)
        )
    }
}

/// The sentence that says what one permanent or `several` are face down: "It's a 2/2 Cyberman
/// artifact creature".
fn what_it_is(way: FaceDownWay, several: bool) -> String {
    let face = crate::FACE_DOWN_COPY.face(way.face());
    let mut words = super::words::types(face.types);
    if let FaceDownWay::TypedArtifactCreature(subtype) | FaceDownWay::TypedCreature(subtype) = way {
        words.insert(0, subtype.name().to_owned());
    }
    let what = words.join(" ");
    let (power, toughness) = (face.power.unwrap_or(0), face.toughness.unwrap_or(0));
    if several {
        format!("They're {power}/{toughness} {what}s")
    } else {
        format!("It's a {power}/{toughness} {what}")
    }
}
