//! Vellum's own face for a card that is face down: the card frame around the card back's art, with
//! the name "Face Down Card" and what everyone may know of the card (its type, its power and
//! toughness, and its ward). Arena shows such a card where a face-down card is read: in the
//! chooser of ways to cast it (`VBLoMG5n7uQ` 23:23.5), on the stack for both players
//! (`VBLoMG5n7uQ` 17:15) and to a player who may not look at the card behind it.

use kit_ui::input::FaceId;
use vellum_messages::Msg;
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{
    Candidate, CardType, CastingName, Facing, ObjectView, PlayerView, StackItem, Status, ZoneName,
};

use super::{CARD_BACK, FaceList, ListedFace, PrintedText, stack_items};
use crate::words::Words;

/// What a cast face down pays rather than the mana cost
/// ([CR 702.37a](https://yawgatog.com/resources/magic-rules/#R70237a)). Arena prints it on the card
/// in the chooser and not on the stack (`VBLoMG5n7uQ` 23:23.5, 17:15.5).
const FACE_DOWN_COST: &str = "{3}";

/// The power and toughness of a face-down permanent unless the effect that put it there says
/// otherwise ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)).
const ORDINARY: [i8; 2] = [2, 2];

/// The face of a face-down card with this `ward` (or other listed abilities), card type and size, which prints the cost of casting it if it is a
/// `way` to cast a card in the chooser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FaceDown {
    ward: Option<String>,
    way: bool,
    artifact: bool,
    type_line: Option<String>,
    pt: Option<[i8; 2]>,
    face: FaceId,
}

impl FaceDown {
    fn body(&self) -> Body<'_> {
        Body {
            artifact: self.artifact,
            type_line: self.type_line.as_deref(),
            pt: self.pt,
        }
    }
}

/// What everyone sees a face-down card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Body<'a> {
    artifact: bool,
    /// The type line, where it has a subtype.
    type_line: Option<&'a str>,
    /// None for a land.
    pt: Option<[i8; 2]>,
}

impl<'a> Body<'a> {
    /// A 2/2 creature.
    const ORDINARY: Body<'static> = Body {
        artifact: false,
        type_line: None,
        pt: Some(ORDINARY),
    };

    /// The body of the face-down `object`. Only one that an effect put onto the battlefield as
    /// something else than a 2/2 creature has another.
    fn of(object: &'a ObjectView) -> Body<'a> {
        if let Some(line) = object.face_down_type.as_deref() {
            let creature = line.split(' ').any(|word| word == "Creature");
            return Body {
                artifact: false,
                type_line: Some(line),
                pt: creature.then(|| object.copy_pt.unwrap_or(ORDINARY)),
            };
        }
        object.copy_pt.map_or(Body::ORDINARY, |pt| Body {
            artifact: object.types.contains(&CardType::Artifact),
            type_line: None,
            pt: Some(pt),
        })
    }
}

/// The rules text everyone may read on the face-down `object`: the abilities that an effect listed
/// for it, or else its ward.
fn rules(object: &ObjectView) -> Option<&str> {
    (object.face_down_rules.as_deref()).or(object.ward.as_deref())
}

/// Whether `object` is a spell cast face down, which the table shows with the face of this module
/// to both players, its caster included.
#[must_use]
pub fn is_face_down_spell(object: &ObjectView) -> bool {
    object.zone == ZoneName::Stack && object.facing == Facing::Down
}

/// The keyword whose line of `rules`, a card's printed rules text, casts the card face down.
#[must_use]
pub fn casts_face_down(rules: &str) -> Option<CastingName> {
    rules.lines().find_map(|line| {
        let word = line.split([' ', '\u{2014}']).next()?;
        match word {
            "Disguise" => Some(CastingName::Disguise),
            "Morph" => Some(CastingName::Morph),
            "Megamorph" => Some(CastingName::Megamorph),
            _ => None,
        }
    })
}

impl FaceList {
    /// Lists the face-down faces that `view` may show: one for each spell and permanent that is
    /// face down, and one for each way to cast a card in hand face down, whether or not it can be
    /// paid for now, since the chooser dims a way that can't. Returns whether any was new.
    pub(super) fn sync_face_down(&mut self, view: &PlayerView, words: &Words) -> bool {
        let mut added = false;
        for object in &view.objects {
            match object.zone {
                ZoneName::Stack | ZoneName::Battlefield if object.facing == Facing::Down => {
                    added |= self.add_face_down_object(object, words);
                }
                ZoneName::Hand => {
                    let kind = (object.name.as_deref())
                        .and_then(|name| self.get(self.face_of(name, 0)?)?.text.rules.as_deref())
                        .and_then(casts_face_down);
                    if let Some(kind) = kind {
                        added |= self.add_way(kind, words);
                    }
                }
                _ => {}
            }
        }
        // The ward of a face-down permanent, which may have left the battlefield since.
        let ability =
            |item: &StackItem| matches!(item, StackItem::Ability { name, .. } if name.is_empty());
        if stack_items(view).any(ability) {
            let ward = words.format(&Msg::hud_inspector_face_down_ward());
            added |= self.add_face_down(Some(&ward), false, Body::ORDINARY, words);
        }
        // A card may also be cast face down from exile or a graveyard.
        if let Status::Deciding { decision } = &view.status {
            if let ShapeBody::Mode {
                selection: Some(selection),
                ..
            } = &decision.prompt.body
                && selection.options.iter().any(|option| option.face_down)
            {
                added |= self.add_face_down(None, false, Body::ORDINARY, words);
            }
            for candidate in &decision.candidates {
                if let Candidate::Cast { casting_costs, .. } = &candidate.option
                    && let Some(cost) = casting_costs.iter().find(|cost| cost.kind.is_face_down())
                {
                    added |= self.add_way(cost.kind, words);
                }
            }
        }
        added
    }

    pub(super) fn add_face_down_object(&mut self, object: &ObjectView, words: &Words) -> bool {
        self.add_face_down(rules(object), false, Body::of(object), words)
    }

    fn add_way(&mut self, kind: CastingName, words: &Words) -> bool {
        let ward = (kind == CastingName::Disguise)
            .then(|| words.format(&Msg::hud_inspector_face_down_ward()));
        self.add_face_down(ward.as_deref(), true, Body::ORDINARY, words)
    }

    fn add_face_down(
        &mut self,
        ward: Option<&str>,
        way: bool,
        body: Body<'_>,
        words: &Words,
    ) -> bool {
        let name = words.format(&Msg::hud_inspector_face_down_card());
        let at = self
            .face_down
            .iter()
            .position(|f| f.ward.as_deref() == ward && f.way == way && f.body() == body);
        // A change of language names the face again.
        if let Some(at) = at
            && self
                .get(self.face_down[at].face)
                .is_some_and(|face| face.names == [name.as_str()])
        {
            return false;
        }
        let (Some(face), Some(back)) = (self.next_id(), self.get(CARD_BACK)) else {
            return false;
        };
        let type_line = match body.type_line {
            Some(line) => line.to_owned(),
            None if body.artifact => words.format(&Msg::hud_inspector_face_down_artifact_type()),
            None => words.format(&Msg::hud_inspector_face_down_type()),
        };
        let listed = ListedFace {
            names: vec![name],
            printed: body.pt.map(|pt| pt.map(i32::from)),
            text: PrintedText {
                mana_cost: way.then(|| FACE_DOWN_COST.to_owned()),
                type_line,
                rules: ward.map(str::to_owned),
                power: body.pt.map(|[power, _]| power.to_string()),
                toughness: body.pt.map(|[_, toughness]| toughness.to_string()),
                ..PrintedText::default()
            },
            half: true,
            ..back.clone()
        };
        self.faces.push(listed);
        let ward = ward.map(str::to_owned);
        let entry = FaceDown {
            ward,
            way,
            artifact: body.artifact,
            type_line: body.type_line.map(str::to_owned),
            pt: body.pt,
            face,
        };
        match at {
            Some(at) => self.face_down[at] = entry,
            None => self.face_down.push(entry),
        }
        true
    }

    /// The face that says what everyone knows of `object`, if it is face down. Allocates nothing.
    #[must_use]
    pub fn face_down(&self, object: &ObjectView) -> Option<FaceId> {
        (object.facing == Facing::Down)
            .then(|| {
                let ward = |ward: Option<&str>| ward == rules(object);
                self.find_face_down(false, Body::of(object), ward)
            })
            .flatten()
    }

    /// The face of the way that casts a card face down with the keyword `kind`.
    #[must_use]
    pub fn face_down_way(&self, kind: CastingName) -> Option<FaceId> {
        (kind.is_face_down())
            .then(|| {
                self.find_face_down(true, Body::ORDINARY, |ward| {
                    ward.is_some() == (kind == CastingName::Disguise)
                })
            })
            .flatten()
    }

    /// The face of an option that puts a card onto the battlefield face down: a 2/2 creature with
    /// no ward, and no cost since it is not cast.
    #[must_use]
    pub fn face_down_option(&self) -> Option<FaceId> {
        self.find_face_down(false, Body::ORDINARY, |ward| ward.is_none())
    }

    /// The face behind the plate of an ability of a face-down permanent, which has no name
    /// ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)). Its controller sees the
    /// same plate as the other player (`VBLoMG5n7uQ` 18:25.0).
    pub(super) fn face_down_source(&self) -> Option<FaceId> {
        self.find_face_down(false, Body::ORDINARY, |ward| ward.is_some())
    }

    fn find_face_down(
        &self,
        way: bool,
        body: Body<'_>,
        ward: impl Fn(Option<&str>) -> bool,
    ) -> Option<FaceId> {
        (self.face_down.iter())
            .find(|entry| entry.way == way && entry.body() == body && ward(entry.ward.as_deref()))
            .map(|entry| entry.face)
    }
}
