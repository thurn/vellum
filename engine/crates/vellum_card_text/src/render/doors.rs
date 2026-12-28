//! The wordings of an effect that unlocks or locks a door ([`Effect::Doors`]), and of a choice
//! of one of several instructions ([`Effect::OneOf`]).

use super::Ctx;
use super::filters::Kind;
use super::words::list;
use crate::continuous::{Duration, Governed, Modification, When};
use crate::effect::{DoorChange, Effect, Objects, Players};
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

    /// "That player chooses draw step, main phase, or combat phase. The player skips each instance
    /// of the chosen step or phase this turn." or "[player] chooses [do this] or [do that]"
    /// ([`crate::ChoiceEffect::OneOfBy`]).
    pub(super) fn chooses_one(&mut self, player: Players, effects: &'static [Effect]) -> String {
        let who = self.player(player);
        let skipped: Option<Vec<String>> = (effects.iter())
            .map(|effect| skipped_this_turn(effect, player).map(str::to_owned))
            .collect();
        if let Some(parts) = skipped {
            return format!(
                "{who} chooses {}. the player skips each instance of the chosen step or phase \
                 this turn",
                list(&parts, "or")
            );
        }
        let either = self.either_instruction(effects).join(", ");
        format!("{who} chooses {either}")
    }
}

/// The step or phase that `effect` has `player` skip for the rest of the turn: "draw step".
fn skipped_this_turn(effect: &Effect, player: Players) -> Option<&'static str> {
    if let Effect::ChangeRule {
        rule,
        duration: Duration::EndOfTurn,
    } = *effect
        && rule.players == player
        && rule.when == When::Never
        && matches!(rule.what, Governed::TakeStep(_) | Governed::TakePhase(_))
    {
        Some(super::words::skipped_noun(rule.what))
    } else {
        None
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
    // The card names what is skipped alone: "chooses draw step, main phase, or combat phase".
    if let Effect::ChangeRule { rule, .. } = *effect
        && let Some(part) = skipped_this_turn(effect, rule.players)
    {
        return super::abilities::sentences(&[part.to_owned()]);
    }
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
