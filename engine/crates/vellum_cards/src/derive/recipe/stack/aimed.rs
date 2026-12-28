//! Openings for a spell that targets a spell by what that spell targets, as "counter target
//! spell that targets a permanent you control" does.

use vellum_card::{CardDef, Filter, Node, Seat, TargetKind};
use vellum_scenario::{Action, Assertion, P0, P1};
use vellum_scenario_types::{ME, THEM};

use super::{add_lands_for_cost, opponent_lead};
use crate::derive::play::Stimulus;
use crate::derive::recipe::opening::Opening;
use crate::{CARDS, names, props};

/// The opponent casts a spell at a creature of player 0's, one at a creature of each player's,
/// and one at their own creature alone. Player 0 answers the first two, and can't answer the
/// last with a spell that needs one of their permanents targeted.
pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let aimed = def.front().abilities.iter().any(|ability| {
        ability.targets().iter().any(|spec| {
            let mut found = false;
            spec.filter.walk(&mut |node| {
                found |= matches!(node, Node::Filter(Filter::Targets { .. }));
            });
            found && spec.kind == TargetKind::Spell
        })
    });
    if !aimed {
        return Vec::new();
    }
    let (mine, theirs) = (props::GREEN_CREATURE.card, props::FLIER.card);
    let lead = |label: &str, spell: &'static str, targets: &[(Seat, &'static str)]| {
        let mut opening = opponent_lead(def, label, spell);
        opening.permanent(P0, mine);
        opening.admit(def, spell);
        let cost = CARDS.get(spell).expect("an implemented card").front().cost;
        add_lands_for_cost(&mut opening.start, P1, cost);
        for &(player, target) in targets {
            opening.aim(player, target);
        }
        opening
    };
    let respond = Stimulus::TryRespond(P0, Action::cast(P0, def.name));
    let one = props::SORCERY.card;
    let mut out = Vec::new();
    for (label, spell, targets) in [
        ("respond to a spell aimed at you", one, &[(P1, mine)][..]),
        (
            "respond to a spell aimed at both players",
            names::COMMON_BOND,
            &[(P1, mine), (P1, theirs)],
        ),
    ] {
        let mut opening = lead(label, spell, targets);
        opening.stimuli.push(respond);
        out.push(opening);
    }
    let mut unanswered = lead("no answer to a spell aimed elsewhere", one, &[(P1, theirs)]);
    unanswered.stimuli.extend([
        Stimulus::TryRespond(
            P0,
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: vellum_card::Zone::Hand,
                card: def.name,
                available: false,
            }),
        ),
        Stimulus::Keep,
    ]);
    out.push(unanswered);
    // Some responses require a spell targeting the player, not a permanent they control.
    let mut player = lead(
        "respond to a spell targeting the player",
        names::LAVA_SPIKE,
        &[],
    );
    player
        .stimuli
        .extend([Stimulus::Aim(THEM.targets_player(ME)), respond]);
    out.push(player);
    out
}
