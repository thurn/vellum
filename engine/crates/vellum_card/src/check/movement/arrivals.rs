//! Where and how an instruction has something arrive or last: destinations, entry changes, kept
//! mana, durations and target restrictions.

use crate::ManaGain;
use crate::PerPlayer;
use crate::continuous::Duration;
use crate::effect::Amount;
use crate::effect::{Effect, Found, PutTo, Revealed};
use crate::{ByType, TargetKind, TargetSpec};

/// Whether `effect` names a destination that only a look has outside one:
/// [`PutTo::BattlefieldOrHand`], which asks about the battlefield, or
/// [`PutTo::BattlefieldFaceDown`].
pub(in crate::check) const fn misplaced_destination(effect: &Effect) -> bool {
    const fn only_a_look(to: PutTo) -> bool {
        matches!(
            to,
            PutTo::BattlefieldOrHand { .. }
                | PutTo::BattlefieldOrHandIf { .. }
                | PutTo::MayEnterMatchingElseHand(_)
                | PutTo::BattlefieldIfElseHand(_)
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldMayTransform
                | PutTo::BattlefieldLandsTapped
                | PutTo::LandsTappedElseHand
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldAttacking
                | PutTo::CastFreeOrBottom
                | PutTo::LibraryBottom
                | PutTo::RevealOnTop
        )
    }
    if let Effect::Search {
        found:
            Found::Split { first, rest }
            | Found::SplitMany { first, rest, .. }
            | Found::Sorted {
                then: first,
                otherwise: rest,
                ..
            }
            | Found::ByType(ByType {
                matching: first,
                otherwise: rest,
                ..
            }),
        ..
    }
    | Effect::SearchZones {
        found: Found::Split { first, rest } | Found::SplitMany { first, rest, .. },
        ..
    } = effect
    {
        only_a_look(*first) || only_a_look(*rest)
    } else if let Effect::RevealUntil {
        then:
            Some(Revealed {
                found: PutTo::BattlefieldIfElseHand(_),
                ..
            }),
        ..
    } = effect
    {
        // The only instruction whose walk reads the filter that sorts the card found.
        false
    } else if let Effect::RevealUntil {
        then: Some(Revealed { found, .. }),
        ..
    }
    | Effect::RevealUntilCounted {
        then: Revealed { found, .. },
        ..
    } = effect
    {
        // The card found may enter under the control of the one who had it revealed, enter
        // attacking, be offered for the battlefield or hand, or be cast.
        let allowed = matches!(
            found,
            PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldAttacking
                | PutTo::CastFreeOrBottom
        ) || matches!(
            found,
            PutTo::BattlefieldOrHand {
                only,
                your_turn: false,
                ..
            } if only.is_empty()
        );
        !allowed && only_a_look(*found)
    } else {
        false
    }
}

/// Whether `effect` keeps mana until some time other than the end of combat or of the turn, which
/// are the only times kept mana empties, or keeps restricted mana until any time but the end of
/// the turn, the one an entry of restricted mana has a flag for. [`crate::ManaGain::OfOneColor`]
/// keeps no restricted mana.
pub(in crate::check) const fn keeps_mana_too_long(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Mana(ManaGain::Kept { until, .. } | ManaGain::KeptInColors(crate::KeptManaInColors { until, .. }))
            if !matches!(until, Duration::EndOfCombat | Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::Mana(ManaGain::KeptRestricted { until, .. }) if !matches!(until, Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::Mana(ManaGain::OfOneColor { terms, .. })
            if match terms.kept {
                Some(Duration::EndOfCombat | Duration::EndOfTurn) => terms.spent_only.is_some(),
                Some(_) => true,
                None => false,
            }
    )
}

/// Whether `effect` lasts until its source exiles another card but is no permission to play one.
pub(in crate::check) const fn outlasts_no_exile(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Modify {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ModifyByChoice(crate::effect::ByChoice {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        }) | Effect::ChangeText {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ChangeRule {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ChangeMana {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::BecomeCopy {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        }
    )
}

/// Whether each of `changed` is a change a permanent can enter with ([`PutOnto::changed`]).
/// [`crate::Modification::Grant`] names one of the grants of the face the instruction is on.
pub(in crate::check) const fn enters_changed(changed: &[crate::Modification]) -> bool {
    let mut i = 0;
    while i < changed.len() {
        // An object has a name to set, never none.
        let named = matches!(changed[i], crate::Modification::SetName(name) if !name.is_empty());
        if !named
            && !matches!(
                changed[i],
                crate::Modification::AddSubtypeWord(_)
                    | crate::Modification::AddKeywords(_)
                    | crate::Modification::AddTypes(_)
                    | crate::Modification::AddColorWords(_)
                    | crate::Modification::SetColorWords(_)
                    | crate::Modification::LoseAllAbilities
                    | crate::Modification::LoseAbility(_)
                    | crate::Modification::RemoveSubtype(_)
                    | crate::Modification::SetTypes(_)
                    | crate::Modification::SetSubtypeWord(_)
                    | crate::Modification::Grant(_)
                    | crate::Modification::SetBasePt(&Amount::Fixed(_), &Amount::Fixed(_))
            )
        {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether each ability `changed` grants is one of the `grants` its face lists ([`crate::Face`]).
pub(in crate::check) const fn grants_listed(
    changed: &[crate::Modification],
    grants: usize,
) -> bool {
    let mut i = 0;
    while i < changed.len() {
        if let crate::Modification::Grant(grant) = changed[i]
            && grant.index() >= grants
        {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether the spec at `i` restricts its targets by who has them in a way no spec of its kind can:
/// "from a single graveyard" is said of graveyard cards, any number of them or a fixed one, "that
/// opponent controls" of permanents, and "from their graveyard"
/// ([`crate::TargetSpec::owned_by_target`]) of graveyard cards after one required target player.
pub(in crate::check) const fn misrestricted(targets: &[TargetSpec], i: usize) -> bool {
    let spec = &targets[i];
    let cards = matches!(spec.kind, TargetKind::GraveyardCard);
    let owner = match spec.owned_by_target {
        Some(owner) => owner as usize,
        None => i,
    };
    (spec.same_owner && !(cards && (spec.required() == 0 || spec.required() == spec.count)))
        // "Target creature card from that player's graveyard" is per owner.
        || !(matches!(spec.per, PerPlayer::No)
            || matches!(spec.kind, TargetKind::Permanent)
            || cards)
        // "In that player's graveyard" follows one required target permanent.
        || match spec.owned_by_controller_of_target {
            Some(of) => {
                !(cards
                    && (of as usize) < i
                    && matches!(targets[of as usize].kind, TargetKind::Permanent)
                    && targets[of as usize].count == 1
                    && !targets[of as usize].optional)
            }
            None => false,
        }
        || (spec.owned_by_target.is_some()
            && !(cards
                && owner < i
                && matches!(targets[owner].kind, TargetKind::Player)
                && targets[owner].count == 1
                && !targets[owner].optional))
}
