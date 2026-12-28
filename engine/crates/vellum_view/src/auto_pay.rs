//! The payment plan Auto Pay takes for the player, chosen by what each plan leaves behind.

use vellum_engine::{Choice, Decision, GameTable, Layout, Opt, Replay, Scratch, State, apply_each};

use crate::prompt::forced;

/// Two plans that only tap lands can still give the spell different results.
/// Keep the payment prompt open so the caster can choose sources or accept Auto Pay.
pub(crate) fn counts_colors<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    matches!(s.pending(), vellum_engine::state::Pending::Casting(_))
        && s.stack().last().is_some_and(|entry| {
            entry.spell().is_some() && t.facts(entry.card(), entry.face()).reads_colors_spent()
        })
}

/// The plan the session takes for its player in `d`, a choice among payment plans open in
/// `s`, if it takes one. It is the engine's first plan that leaves every permanent on the
/// battlefield and the player's life unchanged: it costs only taps, and the plans it is chosen
/// over can differ from it only in which sources they tap, in the mana they leave floating,
/// which empties at the end of the step ([CR 500.5]: "As a step or phase ends ... any unspent
/// mana left in a player's mana pool empties."), or in a cost on top. With an Island and a
/// land that taps for {U} or is sacrificed for {U}{U}, {U}{U} is paid by tapping both rather
/// than sacrificing the second land.
/// Where no plan is that plain but none sacrifices anything, as when a painland's colored
/// mana is needed, it is the first plan. Where every plan that keeps the permanents costs
/// life and another sacrifices a source, such as a Treasure, the choice is the player's.
///
/// Mana the player floated before the cast, as {C} from a land they tapped by hand, is spent
/// first, as Arena's Auto Pay spends it: of the plain plans, the one that leaves the least
/// mana in the pool, the first of those on a tie. With {C} floating and five Islands, {1}{U}
/// taps one Island, not two. With mana floating and no plain plan, or with mana whose
/// spending is remembered (its restrictions or riders), the choice is the player's.
///
/// [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005
pub fn plain_plan<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    scratch: &mut Scratch<L>,
    d: &Decision<L>,
) -> Option<Choice> {
    // A mana ability whose controller chooses who gets its mana is no plan, and theirs to activate.
    let gives_mana = |choice: Choice| {
        matches!(d.candidates.option(choice), Some(Opt::Activate { slot, ability })
            if s.abilities(t, slot).any(|(id, a)| id == ability && a.is_for_chosen_player()))
    };
    if gives_mana(Choice(0)) {
        return None;
    }
    let player = s.player(d.player);
    if !player.remembered_mana().is_empty() || (d.len() > 1 && counts_colors(s, t)) {
        return None;
    }
    let pool = |s: &State<L>| -> u32 {
        (s.player(d.player).mana().amounts_u8().iter())
            .map(|&n| u32::from(n))
            .sum()
    };
    let floated = pool(s) != 0;
    let life = player.life();
    let mut sacrifices = false;
    let mut least: Option<(u32, Choice)> = None;
    let each = &mut |choice, paid: State<L>, _: &mut Scratch<L>| {
        if gives_mana(choice) {
            return true;
        }
        if !(s.battlefield().iter()).all(|&slot| paid.is_current(s.object_ref(slot))) {
            sacrifices = true;
        } else if paid.player(d.player).life() == life {
            let left = pool(&paid);
            if least.is_none_or(|(fewest, _)| left < fewest) {
                least = Some((left, choice));
            }
            // With nothing floated before the cast, the first plain plan is the answer.
            return floated;
        }
        true
    };
    apply_each(forced(s), t, scratch, &mut Replay, d, each);
    if least.is_some() || floated {
        return least.map(|(_, choice)| choice);
    }
    (!sacrifices).then_some(Choice(0))
}
