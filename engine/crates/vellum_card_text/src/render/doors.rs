//! The wordings of an effect that unlocks or locks a door ([`Effect::Doors`]), and of a choice
//! of one of several instructions ([`Effect::OneOf`]).

use super::Ctx;
use super::filters::Kind;
use super::words::list;
use crate::continuous::Modification;
use crate::effect::{DoorChange, Effect, Objects};
use crate::ids::Zone;
use crate::words::Words;
use crate::{Ability, CardDef, FaceIx};

impl Ctx {
    /// "Unlock a locked door of target Room you control", or "lock or unlock a door of a Room
    /// you control".
    pub(super) fn doors(&mut self, rooms: Objects, how: DoorChange) -> Vec<String> {
        let rooms = if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = rooms
        {
            // One door in all, so one of those Rooms.
            self.noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent)
        } else {
            self.objects(rooms)
        };
        vec![match how {
            DoorChange::Unlock => format!("unlock a locked door of {rooms}"),
            DoorChange::LockOrUnlock => format!("lock or unlock a door of {rooms}"),
        }]
    }

    /// "Return an enchantment card from your graveyard to your hand or unlock a locked door of
    /// a Room you control": the instructions its player chooses one of.
    pub(super) fn either_instruction(&mut self, effects: &[Effect]) -> Vec<String> {
        let branches: Vec<String> = effects
            .iter()
            .map(|effect| list(&self.effect(effect), "and"))
            .collect();
        vec![list(&branches, "or")]
    }
}

/// One instruction of an ability of a face of `def`, as its player chooses it while the ability
/// resolves ([`Effect::OneOf`]): "Unlock a locked door of a Room you control."
pub fn render_instruction(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    effect: &Effect,
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.targets = ability.targets();
    super::abilities::sentences(&ctx.effect(effect))
}

/// The option at `place` of a [`ChoiceEffect::ModifyOneOf`](crate::ChoiceEffect::ModifyOneOf)
/// of `ability`, as its card says it: "a blue Frog creature with base power and toughness 1/1".
pub fn render_modify_option(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    option: &[Modification],
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.targets = ability.targets();
    super::abilities::sentences(&[ctx.option_becomes(option)])
}
