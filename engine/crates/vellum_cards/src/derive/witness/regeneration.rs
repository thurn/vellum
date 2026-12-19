//! The witness for a destroy effect's "can't be regenerated".

use vellum_scenario::Permanent;
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::{names, props};

/// `Effect::Destroy`'s `regeneration`: regeneration shields from Death Ward on permanents a
/// destroy effect may take, so that "can't be regenerated" changes what it destroys. With
/// `Regeneration::Allowed` a shield applies and the permanent stays; with `Forbidden` it is
/// destroyed ([CR 701.19c]): "they cause regeneration shields to not be applied."
///
/// A destroy effect's filter decides which of them it can take, so the shields go where the
/// common filters reach: player 0's Dryad Arbor, a creature that is also a land; and two of
/// player 1's, Ornithopter, a colorless artifact creature with flying and mana value 0, and
/// Juggernaut, an artifact creature with power 5. A shield on player 0's creature alone never
/// meets "target creature an opponent controls", "target creature with flying", "target
/// creature with power 4 or greater" or "target artifact".
///
/// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
pub(super) const REGENERATION_SHIELDS: Witness = Witness {
    words: "with regeneration shields",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::DRYAD_ARBOR),
    ],
    theirs: &[
        Permanent::new(names::ORNITHOPTER),
        Permanent::new(names::JUGGERNAUT),
    ],
    hand: &[
        props::REGENERATION.card,
        props::REGENERATION.card,
        props::REGENERATION.card,
    ],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(props::REGENERATION.card),
        ME.targets(names::DRYAD_ARBOR),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::ORNITHOPTER),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::JUGGERNAUT),
        Resolve,
    ],
};
