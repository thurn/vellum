//! The instructions of an effect in the order written, those inside other instructions among them.

use crate::Instruction;
use crate::costs::cost_facts;
use crate::leaf::leaf;
use crate::names::{objects_name, players_name};
use vellum_card::{ChoiceEffect, Effect};

/// What the instructions around one say of it.
#[derive(Clone, Default)]
pub(crate) struct Shape {
    pub(crate) may: bool,
    /// Inside an "each player": who [`Players::ThatPlayer`] stands for.
    pub(crate) that_player: Option<String>,
}

/// [`walk`] for a die roll: the roll, then every instruction one of its results may run.
fn walk_roll(roll: vellum_card::Roll, shape: &Shape, out: &mut Vec<Instruction>) {
    out.push(instruction("RollDie", shape));
    let rows = roll.results.iter().flat_map(|row| row.effect);
    for effect in roll.zero_or_less.iter().chain(rows) {
        walk(effect, shape, out);
    }
}

/// Appends the instructions of `effect` to `out`, in the order written.
#[allow(clippy::too_many_lines, reason = "one arm per kind of instruction")]
pub(crate) fn walk(effect: &Effect, shape: &Shape, out: &mut Vec<Instruction>) {
    match *effect {
        Effect::Sequence(effects) => effects.iter().for_each(|e| walk(e, shape, out)),
        Effect::Throw(throw) => {
            out.push(instruction("Throw", shape));
            walk(&Effect::Sequence(throw.hit), shape, out);
        }
        Effect::If {
            then, otherwise, ..
        } => {
            walk(then, shape, out);
            if let Some(otherwise) = otherwise {
                walk(otherwise, shape, out);
            }
        }
        // "Roll a d20", then the instructions of `zero_or_less` and every row of its results table.
        Effect::RollDie(roll) => walk_roll(roll, shape, out),
        // "Each player rolls a d20", then what is done about the results.
        Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll { then, .. })) => {
            out.push(instruction("RollDie", shape));
            walk(&Effect::Sequence(then), shape, out);
        }
        // "Roll five six-sided dice and store those results on it", and the reroll of some.
        Effect::Choice(
            ChoiceEffect::StoreRollResults { .. } | ChoiceEffect::RerollStoredResults(_),
        ) => out.push(instruction("RollDie", shape)),
        Effect::Choice(ChoiceEffect::ResultTable(results)) => {
            for row in results {
                walk(&Effect::Sequence(row.effect), shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::RollToVisit(_)) => out.push(instruction("RollDie", shape)),
        Effect::Choice(ChoiceEffect::ClaimPrize(prize)) => walk(prize, shape, out),
        // "Flip that many coins", then what is done about them.
        Effect::Choice(ChoiceEffect::FlipCoinsRange(flips)) => {
            out.push(instruction("FlipCoins", shape));
            for effect in flips.outcomes() {
                walk(effect, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => {
            out.push(instruction("FlipCoins", shape));
            walk(both_heads, shape, out);
            walk(both_tails, shape, out);
        }
        Effect::Choice(ChoiceEffect::FlipForOpponents { won, lost }) => {
            out.push(instruction("FlipCoins", shape));
            walk(won, shape, out);
            walk(lost, shape, out);
        }
        // "Choose one result", then what is done with it and with the other one.
        Effect::Choice(ChoiceEffect::AssignPair { first, other }) => {
            walk(first, shape, out);
            walk(other, shape, out);
        }
        Effect::Choice(ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
            out.push(instruction("FlipCoins", shape));
            for reward in rewards {
                walk(reward, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::WithOpponent { then, .. }) => {
            out.push(instruction("WithOpponent", shape));
            walk(then, shape, out);
        }
        Effect::Choice(ChoiceEffect::UnlessSacrifices { otherwise, .. }) => {
            out.push(instruction("UnlessSacrifices", shape));
            walk(otherwise, shape, out);
        }
        Effect::Choice(ChoiceEffect::ControllersMayHaveYouDraw { otherwise, .. }) => {
            out.push(instruction("ControllersMayHaveYouDraw", shape));
            walk(otherwise, shape, out);
        }
        // "Each player votes for past or present", then what the votes do.
        Effect::Choice(
            ChoiceEffect::Vote { then, .. }
            | ChoiceEffect::SecretVote { then, .. }
            | ChoiceEffect::VoteForCards { then, .. }
            | ChoiceEffect::SecretVoteForPlayers { then }
            | ChoiceEffect::SecretVoteForCreatures { then, .. },
        ) => {
            out.push(instruction("Vote", shape));
            walk(then, shape, out);
        }
        Effect::Choice(ChoiceEffect::ForEachVote { then, .. }) => walk(then, shape, out),
        // Players vote or choose in secret, then what the answers do.
        Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => {
            out.push(instruction("SecretChoice", shape));
            for outcome in outcomes {
                walk(outcome, shape, out);
            }
        }
        // One answer for each player, then what each answer does.
        Effect::Choice(choice) if let Some(effects) = choice.after_collected() => {
            out.push(instruction("CollectOptions", shape));
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::Joint(vellum_card::JointChoice::DistinctPlayers(effects))) => {
            out.push(instruction("DistinctPlayers", shape));
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::ModifyInChosenOrder { then, .. }) => {
            out.push(instruction("ChooseInOrder", shape));
            walk(then, shape, out);
        }
        Effect::Choice(ChoiceEffect::JoinMana { then }) => {
            out.push(instruction("JoinMana", shape));
            walk(then, shape, out);
        }
        // XMage asks each player for X in the same way.
        Effect::Keyword(vellum_card::KeywordEffect::Players(
            vellum_card::PlayersEffect::PayManaInTurns(_),
        )) => out.push(instruction("JoinMana", shape)),
        Effect::RollAgain => out.push(instruction("RollAgain", shape)),
        Effect::ReverseTurnOrder => out.push(instruction("ReverseTurnOrder", shape)),
        Effect::Repeat {
            body,
            stop: vellum_card::Stop::UnlessThen { then, .. },
            ..
        } => {
            walk(body, shape, out);
            walk(then, shape, out);
        }
        // "Repeat this process X more times", or "if [condition], repeat this process": what each
        // pass does, said once.
        Effect::Repeat {
            body,
            stop:
                vellum_card::Stop::Times(_)
                | vellum_card::Stop::Unless(_)
                | vellum_card::Stop::UnlessPaid,
            ..
        } => walk(body, shape, out),
        Effect::May { effect, .. } => {
            let inner = Shape {
                may: true,
                ..shape.clone()
            };
            walk(effect, &inner, out);
        }
        Effect::ForEachPlayer {
            players, effect, ..
        } => {
            let inner = Shape {
                that_player: Some(players_name(&players, shape)),
                ..shape.clone()
            };
            walk(effect, &inner, out);
        }
        // "The next time they would draw a card this turn, instead", then what they do, or the same of
        // each draw.
        Effect::ReplaceNextDraw {
            player, instead, ..
        } => {
            out.push(Instruction {
                player: Some(players_name(&player, shape)),
                ..instruction("ReplaceNextDraw", shape)
            });
            let inner = Shape {
                that_player: Some(players_name(&player, shape)),
                ..shape.clone()
            };
            walk(instead, &inner, out);
        }
        // "The next time you would lose the game this turn, instead", then what is done.
        Effect::Keyword(vellum_card::KeywordEffect::NextTime(
            vellum_card::NextTime::LoseGame { instead },
        )) => {
            out.push(instruction("ReplaceNextLoss", shape));
            walk(instead, shape, out);
        }
        // "For each of those cards", then what is done for each.
        Effect::ForEachObject { objects, effect } => {
            out.push(Instruction {
                objects: Some(objects_name(&objects)),
                ..instruction("ForEachObject", shape)
            });
            walk(effect, shape, out);
        }
        Effect::WithSavedCount(_, body) => {
            out.push(instruction("WithSavedCount", shape));
            walk(body, shape, out);
        }
        // "For each color", then the choice and the counters.
        Effect::ForEachColor(body) => {
            out.push(instruction("ForEachColor", shape));
            walk(body, shape, out);
        }
        // "[Do this] or [do that]", then each instruction it chooses among.
        Effect::OneOf(effects) => {
            out.push(instruction("OneOf", shape));
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        // "[Player] faces a villainous choice", then the two instructions.
        Effect::Choice(ChoiceEffect::OneOfBy {
            player,
            effects,
            villainous: true,
        }) => {
            out.push(Instruction {
                player: Some(players_name(&player, shape)),
                ..instruction("VillainousChoice", shape)
            });
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        Effect::Unless {
            effect,
            player,
            cost,
        }
        | Effect::UnlessAny {
            effect,
            players: player,
            cost,
        } => {
            out.push(Instruction {
                cost: cost_facts(&cost),
                player: Some(players_name(&player, shape)),
                ..instruction("Unless", shape)
            });
            walk(effect, shape, out);
        }
        // Each player's offer, then what happens to those who did not take it.
        Effect::EachMayPay {
            players,
            cost,
            then_unpaid,
        } => {
            out.push(Instruction {
                cost: cost_facts(&cost),
                player: Some(players_name(&players, shape)),
                ..instruction("EachMayPay", shape)
            });
            walk(then_unpaid, shape, out);
        }
        // "Discover 10", then what is said of the discovered card.
        Effect::Discover {
            then: Some(then), ..
        } => {
            out.push(leaf(effect, shape));
            walk(then, shape, out);
        }
        _ => out.push(leaf(effect, shape)),
    }
}

pub(crate) fn instruction(kind: &str, shape: &Shape) -> Instruction {
    Instruction {
        kind: kind.to_owned(),
        may: shape.may,
        ..Instruction::default()
    }
}
