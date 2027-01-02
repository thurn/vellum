//! Applying continuous effects that reach objects off the battlefield, and testing which
//! changes can reach there.
//!
//! Implements: none. Applies the layer changes selected for zones outside the battlefield.

use vellum_card::Types;

use super::SoFar;
use crate::effects::LayerChange;
use crate::layout::Layout;
use crate::table::GameTable;

/// Applies `change`, a change of layer 4, 5 or 6, to characteristics off the battlefield, as the
/// layers apply it to a permanent.
pub(super) fn apply(t: &GameTable, so_far: &mut SoFar, change: LayerChange) {
    match change {
        // see CR 613.1d: "Layer 4: Type-changing effects are applied. These include effects that
        // change an object's card type, subtype, and/or supertype."
        LayerChange::AddTypes(types) => so_far.types = so_far.types.union(types),
        LayerChange::AddSupertypes(set) => so_far.supertypes = so_far.supertypes.union(set),
        LayerChange::RemoveSupertypes(set) => {
            so_far.supertypes = so_far.supertypes.minus(set);
        }
        // see CR 205.1a: "If an object's card type is removed, the subtypes correlated with that
        // card type will remain if they are also the subtypes of a card type the object
        // currently has; otherwise, they are also removed".
        LayerChange::RemoveTypes(types) => {
            so_far.types = so_far.types.minus(types);
            so_far.subtypes = so_far.subtypes.of_types(t.subtypes(), so_far.types);
        }
        LayerChange::SetTypes(types) => {
            so_far.types = types;
            so_far.subtypes = so_far.subtypes.of_types(t.subtypes(), types);
        }
        LayerChange::RemoveSubtype(subtype) => {
            so_far.subtypes = so_far.subtypes.without(t.subtypes(), subtype);
        }
        LayerChange::AddSubtype(subtype) => {
            so_far.subtypes = so_far.subtypes.with(t.subtypes(), subtype);
        }
        // see CR 205.1a: "when an effect sets one or more of an object's subtypes, the new
        // subtype(s) replaces any existing subtypes from the appropriate set".
        LayerChange::SetSubtype(subtype) => {
            let kept = (so_far.subtypes).without_types(t.subtypes(), subtype.card_type());
            so_far.subtypes = kept.with(t.subtypes(), subtype);
        }
        LayerChange::LoseCreatureTypes => {
            so_far.subtypes = so_far.subtypes.without_types(t.subtypes(), Types::CREATURE);
        }
        // see CR 205.3d: "An object can’t gain a subtype that doesn’t correspond to one of
        // that object’s types."
        LayerChange::AddEveryCreatureType => {
            if so_far
                .types
                .intersects(Types::CREATURE.union(Types::KINDRED))
            {
                so_far.subtypes = so_far.subtypes.with_every_creature_type();
            }
        }
        // see CR 205.3d, see CR 205.3i: every nonbasic land type on a land.
        LayerChange::AddEveryNonbasicLandType => {
            if so_far.types.intersects(Types::LAND) {
                so_far.subtypes = so_far.subtypes.with_every_nonbasic_land_type();
            }
        }
        // see CR 613.1e: "Layer 5: Color-changing effects are applied."
        LayerChange::SetColors(colors) => so_far.colors = colors,
        LayerChange::AddColors(colors) => so_far.colors = so_far.colors.union(colors),
        // See CR 613.1f: "Layer 6: Ability-adding effects, keyword counters, ability-removing
        // effects, and effects that say an object can’t have an ability are applied."
        LayerChange::AddKeywords(keys) => so_far.keywords = so_far.keywords.union(keys),
        LayerChange::LoseAllAbilities => so_far.keywords = vellum_card::Keywords::NONE,
        LayerChange::Control(_)
        | LayerChange::SetLandTypes(_)
        | LayerChange::AddEveryBasicLandType
        | LayerChange::AddEveryLandType
        | LayerChange::Grant(..)
        | LayerChange::GrantAbout { .. }
        | LayerChange::LoseNonManaAbilities
        | LayerChange::LoseLandTypes
        | LayerChange::LoseAbility(_)
        | LayerChange::LoseThisAbility(_)
        | LayerChange::LoseKeywords(_)
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::LoseProtection
        | LayerChange::LoseBandsWithOther
        | LayerChange::LoseWard
        | LayerChange::LoseLandwalk
        | LayerChange::ForbidKeywords(_)
        | LayerChange::DefinedPower(_)
        | LayerChange::DefinedToughness(_)
        | LayerChange::SetBasePt(..)
        | LayerChange::SetBasePower(_)
        | LayerChange::SetStickerPt(..)
        | LayerChange::SetBaseToughness(_)
        | LayerChange::ModifyPt(..)
        | LayerChange::SwitchPt
        | LayerChange::Read { .. }
        | LayerChange::DefinedPt(..)
        | LayerChange::AddProtection(_)
        | LayerChange::ProtectChosen { .. }
        | LayerChange::Protect { .. }
        | LayerChange::GrantEscape
        | LayerChange::GrantRetrace
        | LayerChange::GrantJumpStart
        | LayerChange::GrantBeamMeUp
        | LayerChange::GrantMiracle
        | LayerChange::GrantDredge
        | LayerChange::GrantMayhem
        | LayerChange::GrantFlashback
        | LayerChange::GrantToCards
        | LayerChange::GrantEncoreForManaValue
        | LayerChange::SetName(_)
        | LayerChange::Lend { .. }
        | LayerChange::LendCard { .. } => {
            unreachable!("the card table admits only changes of types, colors and keywords here")
        }
    }
}

/// Whether the effects that reach other zones could hold `change`: a change of card types,
/// supertypes, subtypes, colors or keywords, which [`crate::state::State::elsewhere`] applies, or
/// escape, which [`crate::state::State::escape_from`] reads. A land type's mana abilities (see CR
/// 305.7) are none of these.
pub fn reaches<L: Layout>(change: LayerChange<L>) -> bool {
    matches!(
        change,
        LayerChange::AddTypes(_)
            | LayerChange::AddSupertypes(_)
            | LayerChange::RemoveSubtype(_)
            | LayerChange::RemoveTypes(_)
            | LayerChange::SetTypes(_)
            | LayerChange::AddSubtype(_)
            | LayerChange::SetSubtype(_)
            | LayerChange::LoseCreatureTypes
            | LayerChange::SetColors(_)
            | LayerChange::AddColors(_)
            | LayerChange::AddKeywords(_)
            | LayerChange::GrantEscape
            | LayerChange::GrantRetrace
            | LayerChange::GrantJumpStart
            | LayerChange::GrantBeamMeUp
            | LayerChange::GrantMiracle
            | LayerChange::GrantDredge
            | LayerChange::GrantMayhem
            | LayerChange::GrantFlashback
            | LayerChange::GrantToCards
            | LayerChange::GrantEncoreForManaValue
            | LayerChange::AddEveryCreatureType
            | LayerChange::AddEveryNonbasicLandType
            | LayerChange::LoseAllAbilities
            | LayerChange::ModifyPt(..)
    )
}
