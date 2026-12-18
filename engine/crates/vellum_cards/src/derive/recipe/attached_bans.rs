//! An opening for an Aura's ban on the creature it enchants, such as "Enchanted creature can't
//! attack or block.": player 0 casts the Aura on a creature, then attacks.

use vellum_card::{CardDef, Seat, Subtype, Words};
use vellum_engine::TurnStep;
use vellum_scenario::P0;

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::props;

/// Player 0 casts the Aura on a creature of `whose`, then goes to combat with a ground
/// creature. On player 0's own creature, a ban on attacking shows; on the opponent's flier,
/// the only creature of theirs that starts untapped, a ban on blocking shows. `None` for a
/// card that is not an Aura, which no cast puts on a creature.
pub(super) fn enchant_then_attack(def: &'static CardDef, whose: Seat) -> Option<Opening> {
    if !def
        .front()
        .subtypes
        .read(&Words::NONE)
        .contains(Subtype::Aura)
    {
        return None;
    }
    let (label, enchanted) = if whose == P0 {
        ("enchant your attacker", props::GREEN_CREATURE.card)
    } else {
        ("enchant the opponent's blocker", props::FLIER.card)
    };
    let mut out = Opening::new(def, Place::Hand, label);
    out.permanent(P0, props::GREEN_CREATURE.card);
    out.cast(def, P0, def.name);
    out.aim(P0, enchanted);
    out.stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
    out.stimuli.push(Stimulus::Keep);
    Some(out)
}
