//! Witnesses for instructions that deal or prevent damage.

use vellum_card::{CardDef, Effect, PreventSide, Recipients};
use vellum_scenario::Permanent;
use vellum_scenario_types::ME;

use super::Witness;
use super::followed::{Followed, openings_with};
use crate::names;

/// `Effect::DealDamage` to a creature: player 1's 2/10 with no abilities, which survives up to
/// nine damage, so the damage marked on it, which the snapshot shows, is the amount dealt.
/// Every creature in the opening positions dies to two or three damage, and then a neighbour
/// that deals one more or one less ends the same.
pub(super) const LARGE_CREATURE: Witness = Witness {
    words: "with a creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A shield against damage to a player shows nothing until damage comes. Player 0 casts
/// Flame Rift ("deals 4 damage to each player") once the shield is up, so each life total
/// shows how much was prevented and for whom: a shield moved to the other player, one that
/// prevents all of the damage or one more or less of it, or one that no longer covers
/// players, each leaves different totals.
const DAMAGE_EACH_PLAYER: Witness = Witness {
    words: "then deal 4 damage to each player",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[],
    hand: &[names::FLAME_RIFT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// As [`DAMAGE_EACH_PLAYER`] for a shield on a permanent: player 0 casts Pyroclasm ("deals 2
/// damage to each creature"), and the damage marked on each creature that survives it, which
/// the snapshot shows, is what the shield let through. Player 1's 2/10 survives two damage,
/// so a shield on it that prevents one more or one less still shows.
const DAMAGE_EACH_CREATURE: Witness = Witness {
    words: "then deal 2 damage to each creature",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[names::PYROCLASM],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The positions from which each spell or activated ability of `def` that prevents damage to
/// a player or a permanent is played again and followed by damage to every recipient of that
/// class: [`DAMAGE_EACH_PLAYER`] when the shield may cover a player, [`DAMAGE_EACH_CREATURE`]
/// when it may cover a permanent. A shield only on what a permanent deals is left out, since
/// neither spell's damage comes from a permanent.
pub(super) fn prevention_followed(def: &CardDef) -> Vec<Followed> {
    let shields = |players: bool| {
        move |effect: &Effect| match *effect {
            Effect::PreventDamage { to, side, .. } if side != PreventSide::By => match to {
                Recipients::Players(_) => players,
                Recipients::Permanents(_) => !players,
                Recipients::Both(..) => true,
            },
            _ => false,
        }
    };
    let mut out = Vec::new();
    for (players, witness, spell) in [
        (true, &DAMAGE_EACH_PLAYER, names::FLAME_RIFT),
        (false, &DAMAGE_EACH_CREATURE, names::PYROCLASM),
    ] {
        let only = openings_with(def, &shields(players));
        if !only.is_empty() {
            out.push(Followed {
                witness,
                only: Some(only),
                then: Some(ME.casts(spell)),
            });
        }
    }
    out
}
