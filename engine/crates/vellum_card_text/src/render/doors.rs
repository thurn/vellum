//! The wordings of an effect that unlocks or locks a door ([`Effect::Doors`]), and of a choice
//! of one of several instructions ([`Effect::OneOf`]).

use super::Ctx;
use super::clauses::subject_of;
use super::filters::Kind;
use super::words::{capitalized, list};
use crate::continuous::{Duration, Governed, Modification, RuleChange, When};
use crate::effect::{ChoiceEffect, DoorChange, Effect, Objects, Players};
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
            .map(|effect| {
                let said = list(&self.effect(effect), "and");
                // The "or" already offers the choice: "or this creature gains flying, first
                // strike, or trample".
                if matches!(effect, Effect::ModifyByChoice(_)) {
                    said.replacen(" your choice of ", " ", 1)
                } else {
                    said
                }
            })
            .collect();
        vec![list(&branches, "or")]
    }

    /// "They lose 2 life", "you draw two cards": one option of a villainous choice. Another player is
    /// spoken of, so each of the controller's instructions says "you", but for "destroy all
    /// creatures". What an instruction does "if you gain control of a creature this way" is a
    /// sentence of its own.
    fn villainous_option(&mut self, option: &Effect) -> String {
        let mut steps = match option {
            Effect::Sequence(steps) => steps,
            step => std::slice::from_ref(step),
        };
        let mut clauses = Vec::new();
        // "You gain control of a creature of your choice that player controls until end of turn."
        if let [
            choice @ Effect::Choose {
                player: Players::You,
                optional: false,
                ..
            },
            gain @ Effect::Modify {
                objects: Objects::Those,
                modifications: [Modification::Control],
                ..
            },
            rest @ ..,
        ] = steps
        {
            let choice = self.effect(choice).concat();
            let one = choice.strip_prefix("choose ").unwrap_or(&choice);
            let one = one.replacen(" defending player", " of your choice defending player", 1);
            self.state_you = true;
            let gain = self.effect(gain).concat();
            clauses.push(gain.replacen("control of it", &format!("control of {one}"), 1));
            steps = rest;
        }
        let mut then = String::new();
        for step in steps {
            self.state_you =
                subject_of(step) == Some(Players::You) && !matches!(step, Effect::Destroy { .. });
            let said = self.effect(step);
            if let Effect::Keyword(crate::KeywordEffect::Combat(
                crate::CombatEffect::AttackAfterControl { .. },
            )) = step
            {
                then = format!(". {}", capitalized(&said.concat()));
            } else {
                clauses.extend(said);
            }
        }
        self.state_you = false;
        // "That player" is the one who chooses, so your opponents are said to be yours.
        format!("{}{then}", list(&clauses, "and"))
            .replace("defending player", "that player")
            .replace("each opponent", "each of your opponents")
    }

    /// "That player chooses draw step, main phase, or combat phase. The player skips each instance
    /// of the chosen step or phase this turn." or "[player] chooses [do this] or [do that]"
    /// ([`crate::ChoiceEffect::OneOfBy`]). A villainous one is "[player] faces a villainous choice
    /// — They [do this], or they [do that]" (see CR 701.55a).
    pub(super) fn chooses_one(
        &mut self,
        player: Players,
        effects: &'static [Effect],
        villainous: bool,
    ) -> String {
        if !villainous && let Some(said) = self.chooses_a_type_to_phase(player, effects) {
            return said;
        }
        let who = self.player(player);
        if villainous {
            let (they, group) = (self.that_player.replace("they"), self.group.take());
            let options: Vec<String> = (effects.iter())
                .map(|option| self.villainous_option(option))
                .collect();
            (self.that_player, self.group) = (they, group);
            let options = capitalized(&options.join(", or "));
            return format!("{who} faces a villainous choice — {options}");
        }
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

impl Ctx {
    /// What a rule change says of a player's next turn in words of its own: "During target opponent's
    /// next turn, creatures that player controls attack this planeswalker if able", or "target
    /// opponent skips all combat phases of their next turn".
    pub(super) fn during_next_turn(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        self.attack_next_turn(rule, duration)
            .or_else(|| self.attack_each_other(rule, duration))
            .or_else(|| self.skips_next_turn(rule, duration))
    }

    /// "Target opponent skips all combat phases of their next turn."
    fn skips_next_turn(&mut self, rule: &RuleChange, duration: Duration) -> Option<String> {
        if !rule.what.takes_part_of_turn() || duration != Duration::DuringTheirNextTurn {
            return None;
        }
        let skipped = super::words::skipped_noun(rule.what);
        Some(self.clause(rule.players, ("skip", "skips"), |ctx| {
            let whose = ctx.possessive(rule.players);
            format!("all {skipped}s of {whose} next turn")
        }))
    }
}

impl Ctx {
    /// "Choose left or right. Until your next turn, each player may attack only the nearest opponent
    /// in the last chosen direction and planeswalkers controlled by that opponent.": the two ways a
    /// [`Governed::AttackNearest`] can go, for the same players and the same time.
    pub(super) fn chosen_direction(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let mut ways = Vec::with_capacity(options.len());
        let mut said = None;
        for option in options {
            let Effect::ChangeRule { rule, duration } = *option else {
                return None;
            };
            let Governed::AttackNearest(direction) = rule.what else {
                return None;
            };
            if *said.get_or_insert((rule.players, duration)) != (rule.players, duration) {
                return None;
            }
            ways.push(direction.word().to_owned());
        }
        let (players, duration) = said?;
        let who = self.player(players);
        let only = super::rules::combat::nearest_only(&who, "in the last chosen direction");
        let suffix = super::words::duration_suffix(duration, &self.this);
        Some(vec![
            format!("choose {}", list(&ways, "or")),
            format!("{only}{suffix}"),
        ])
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
    if let Effect::Choice(ChoiceEffect::AssignPair { first, .. }) = *effect {
        ctx.result = Some("the chosen result");
        return super::abilities::sentences(&ctx.effect(first));
    }
    // Each option stands alone in the chooser. Keep the same subjects as the printed
    // choice so an instruction to the controller is never addressed to the choosing player.
    if ability.has_villainous_choice() {
        ctx.that_player = Some("they");
        return super::abilities::sentences(&[ctx.villainous_option(effect)]);
    }
    // "Choose left or right": the card names each direction alone.
    if let Effect::ChangeRule { rule, .. } = *effect
        && let Governed::AttackNearest(direction) = rule.what
    {
        return super::abilities::sentences(&[direction.word().to_owned()]);
    }
    if let Effect::Choice(
        crate::ChoiceEffect::RotateNonlands(left) | crate::ChoiceEffect::ClaimFromNext { left, .. },
    ) = *effect
    {
        return super::abilities::sentences(&[super::joint::side(left).to_owned()]);
    }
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
