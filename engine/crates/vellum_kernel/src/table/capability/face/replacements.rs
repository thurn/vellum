//! The mechanics a replacement effect needs in the game that contains it.
//! Implements: none. Selects the capabilities from the card definition.

use vellum_card::{Amount, Draws, Node, Objects, PaidAmount, Replaced, Replacement, Rewrite};

use super::{Capabilities, Capability};

/// Whether the replacement, or the condition on it, reads the mana spent to cast its permanent.
fn reads_mana_spent(replacement: &Replacement, condition: Option<&vellum_card::Condition>) -> bool {
    let mut conditional = false;
    if let Some(condition) = condition {
        condition.walk(&mut |node| {
            conditional |= matches!(
                node,
                Node::Amount(Amount::Paid(PaidAmount::ManaSpent(Objects::This)))
            );
        });
    }
    conditional
        || matches!(
            replacement.rewrite,
            Rewrite::EntersWithCounters(_, Amount::Paid(PaidAmount::ManaSpent(_)))
                | Rewrite::EntersWithCountersAnd(_, Amount::Paid(PaidAmount::ManaSpent(_)), _)
                | Rewrite::EntersWithCountersAndAbility(
                    _,
                    Amount::Paid(PaidAmount::ManaSpent(_)),
                    _
                )
        )
}

/// The capabilities a replacement effect gives a game. Each test reads a different field of the
/// replacement, so they are separate tests: as arms of one match, the first to accept a
/// replacement would hide the others.
pub(super) fn replacement_capabilities(
    replacement: &Replacement,
    condition: Option<&vellum_card::Condition>,
) -> Capabilities {
    let mut found = Capabilities::NONE;
    let sets_life = matches!(replacement.rewrite, Rewrite::TransformAndSetLifeOrLose(_));
    found |= Capabilities::when(sets_life, Capability::GatherDamage);
    // It reads the life that all the damage dealt at one time has a player lose and gain.
    if matches!(replacement.rewrite, Rewrite::DamageLifeFloor(_)) {
        found |= Capability::DamageLifeFloor.bit() | Capability::GatherDamage.bit();
    }
    found |= Capabilities::when(
        replacement.is_of_its_own_counters(),
        Capability::ReplacesOwnCounters,
    );
    let dredges = matches!(replacement.rewrite, Rewrite::Dredge(_));
    found |= Capabilities::when(dredges, Capability::Dredge);
    if let Rewrite::EnterTappedForCounters(kind, _) = replacement.rewrite {
        found |=
            Capability::PlayerCounters.bit() | super::super::keywords::counter_capabilities(kind);
    }
    // It gives them to players, and the walk of the card finds what their kind needs.
    if matches!(
        replacement.rewrite,
        Rewrite::PreventRemoveAndDistribute { .. }
    ) {
        found |= Capability::PlayerCounters.bit();
    }
    // Sunburst counts the colors of mana spent to cast its spell (see CR 702.44a).
    if matches!(replacement.rewrite, Rewrite::Sunburst) {
        found |= Capability::ColorsSpent.bit();
    }
    // Compleated counts the life paid for its spell's Phyrexian symbols (see CR 702.150a).
    if matches!(replacement.rewrite, Rewrite::Compleated) {
        found |= Capability::Compleated.bit();
    }
    found |= asked_of_damage(replacement.rewrite);
    // A permanent that enters as a copy counts the mana spent on the card that became it, which
    // does not read it itself, so every spell records what it spent. That card's mana decides
    // how many counters the copy enters with, or whether a conditional replacement applies, as
    // "if it wasn't cast or no mana was spent to cast it" does.
    if reads_mana_spent(replacement, condition) {
        found |= Capability::ManaSpentOnAnySpell.bit() | Capability::EntersReadingManaSpent.bit();
    }
    // "If a red source you control would deal damage" asks what a source that has left was and who
    // controlled it, so that source keeps its last-known information (see CR 608.2h).
    if matches!(replacement.replaces, Replaced::Damage(matching)
        if matching.source != vellum_card::Filter::Any)
    {
        found |= Capability::ReadsSourceStats.bit();
    }
    // "Damage by spells that target it": a resolving spell has no stack entry left to ask.
    if matches!(replacement.replaces, Replaced::Damage(matching)
        if matching.source.reads_spell_targets())
    {
        found |= Capability::ReadsResolvingTargets.bit();
    }
    // The controller of a source that has left draws, as it last existed (see CR 608.2h).
    if matches!(
        replacement.rewrite,
        Rewrite::PreventAndSourceControllerDraws
    ) {
        found |= Capability::RecordsDamageSources.bit();
    }
    // Making it day as a permanent enters starts day and night, which then change as each
    // turn begins by the spells its previous active player cast (see CR 502.2); the
    // designation is kept among the player marks.
    if matches!(replacement.rewrite, Rewrite::BecomesDay) {
        found |= Capability::DayNight.bit()
            | Capability::SpellsCast.bit()
            | Capability::PlayerMarks.bit();
    }
    // A permanent with exchanged text has abilities of a face that is not its own, as a merged
    // permanent has.
    if matches!(replacement.rewrite, Rewrite::ExchangeRulesTextWithChosen(_)) {
        found |= Capability::Merges.bit();
    }
    found |= chosen_keywords(replacement.rewrite);
    if let Replaced::Draw(_, draws) = replacement.replaces {
        found |= draw_counts(draws);
    }
    if matches!(
        replacement.replaces,
        Replaced::Tokens {
            first_each_turn: true,
            ..
        }
    ) {
        found |= Capability::FirstTokensEachTurn.bit();
    }
    if matches!(
        replacement.replaces,
        Replaced::CoinFlips {
            first_each_turn: true,
            ..
        }
    ) {
        found |= Capability::FirstFlipsEachTurn.bit();
    }
    if matches!(replacement.rewrite, Rewrite::MayToLibraryTop) {
        found |= ON_TOP;
    }
    if asks_while_paying(replacement) {
        found |= Capability::ManaReplacementOrder.bit();
    }
    let acts = acts_as(replacement);
    if acts != Capabilities::NONE {
        found |= acts;
    } else if replacement.replaces.is_destruction() {
        found |= Capability::ReplacesDestruction.bit();
    } else if matches!(replacement.rewrite, vellum_card::Rewrite::EnterAsCopyOf(_)) {
        found |= Capability::CopiesToEnter.bit() | Capability::ChoosesAsEnters.bit();
    } else if matches!(replacement.rewrite, Rewrite::SacrificeAllFirst(_)) {
        // Nothing is asked: whatever moves the permanent does the sacrificing.
        found |= Capability::SacrificesNamesakes.bit();
    } else if replacement.asks_as_enters() {
        found |= Capability::ChoosesAsEnters.bit() | Capability::ChoosesAsSpellResolves.bit();
    }
    found
}

/// The keywords a permanent may choose as it enters are ones the game may grant.
fn chosen_keywords(rewrite: Rewrite) -> Capabilities {
    let among = if let Rewrite::ChooseKeywords { among, .. } = rewrite {
        among
    } else {
        &[]
    };
    among.iter().fold(Capabilities::NONE, |found, &keyword| {
        found | crate::table::capability::keywords::granted_keyword_capabilities(keyword)
    })
}

/// What a permanent that does something as it transforms, becomes attached or is turned face up
/// needs, or nothing for an event of another kind.
fn acts_as(replacement: &Replacement) -> Capabilities {
    let replaces = replacement.replaces;
    let transforms = matches!(replaces, Replaced::ThisTransforms);
    let attaches = matches!(replaces, Replaced::ThisAttaches(_));
    // One that chooses a value and enters attached chooses it as it enters.
    let enters_choosing = attaches && matches!(replacement.rewrite, Rewrite::Choose(..));
    let turned_up = matches!(replaces, Replaced::ThisTurnedFaceUp);
    Capabilities::when(transforms, Capability::ActsAsTransforms)
        | Capabilities::when(attaches, Capability::ActsAsAttached)
        | Capabilities::when(enters_choosing, Capability::ChoosesAsEnters)
        | Capabilities::when(turned_up, Capability::ActsAsTurnedUp)
}

/// What `rewrite` has the game ask each time damage is dealt to a permanent: whether a planeswalker
/// keeps one loyalty counter, or whether the permanent is healed of earlier damage.
fn asked_of_damage(rewrite: Rewrite) -> Capabilities {
    let leaves_one = matches!(rewrite, Rewrite::LeaveOneLoyalty);
    let heals = matches!(rewrite, Rewrite::DealAndClearPriorDamage);
    Capabilities::when(leaves_one, Capability::LeavesOneLoyalty)
        | Capabilities::when(heals, Capability::HealsPriorDamage)
}

/// Whether `replacement` may ask something as a mana ability is activated, whose damage or life gain
/// it replaces: which cards to exile
/// or permanents to sacrifice for the damage, or what the cards drawn instead of the life ask. Or as
/// a cost mills: whether it applies before an effect that adds to the cards (see CR 616.1). Or as a
/// cost rolls a die: whether to change its result.
fn asks_while_paying(replacement: &Replacement) -> bool {
    let multiplies_milling = matches!(replacement.replaces, Replaced::Mill(_))
        && matches!(replacement.rewrite, Rewrite::Multiply(_));
    multiplies_milling
        || matches!(
            replacement.rewrite,
            Rewrite::PreventAndExileFromGraveyard
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::DrawInstead
                | Rewrite::AdjustDie { .. }
                | Rewrite::PaidRerollOnce(_)
                | Rewrite::ExchangeDieWithBasePt { .. }
        )
}

/// What a game needs for [`Rewrite::MayToLibraryTop`]. A permanent sacrificed for a cost asks its
/// controller, so an action that pays one runs where it can stop, as one that makes mana does.
const ON_TOP: Capabilities = Capabilities::any_of([
    Capability::MayDieOntoLibrary,
    Capability::ManaReplacementOrder,
]);

/// What a game needs for the replacements of a permanent's own death that `grants` give
/// ([`crate::listener::replaces_own_death`]).
pub(super) fn granted_of_death(grants: &[vellum_card::Ability]) -> Capabilities {
    if grants.iter().any(crate::listener::replaces_own_death) {
        ON_TOP
    } else {
        Capabilities::NONE
    }
}

/// What a game needs for the replacement of a permanent's own leaving that `grants` give
/// ([`crate::listener::replaces_own_leaving`]).
pub(super) fn granted_of_leaving(grants: &[vellum_card::Ability]) -> Capabilities {
    Capabilities::when(
        grants.iter().any(crate::listener::replaces_own_leaving),
        Capability::GrantsLeavingExiled,
    )
}

/// What a game needs for the replacements of a player's draws or of how other permanents enter that
/// `grants` give ([`crate::listener::replaces_another_event`]).
pub(super) fn granted_of_other_events(grants: &[vellum_card::Ability]) -> Capabilities {
    Capabilities::when(
        (grants.iter()).any(|a| crate::listener::replaces_another_event(a).is_some()),
        Capability::GrantsOtherReplacement,
    )
}

/// What a game needs for a card that gives spells sunburst: any permanent spell may gain it after
/// it is paid for, so each remembers the colors of mana spent on it (see CR 702.44a).
pub(super) fn granted_sunburst(grants: &[vellum_card::Ability]) -> Capabilities {
    let gives = (grants.iter())
        .any(|a| (a.replacement()).is_some_and(|r| matches!(r.rewrite, Rewrite::Sunburst)));
    Capabilities::when(gives, Capability::GrantsSunburst)
}

/// What a replacement of `draws` counts: the cards drawn this turn or in the draw step, and the
/// draws that would have happened.
fn draw_counts(draws: Draws) -> Capabilities {
    match draws {
        Draws::ExceptFirstInDrawStep | Draws::FirstInDrawStep => Capability::DrewInDrawStep.bit(),
        Draws::FirstExceptDrawStepFirst | Draws::FirstEachTurn => {
            Capability::DrewInDrawStep.bit() | Capability::FirstDrawsEachTurn.bit()
        }
        Draws::Nth(_) | Draws::FirstTo(_) => Capability::CardsDrawn.bit(),
        Draws::Each | Draws::FromCyclingOtherNonland => Capabilities::NONE,
    }
}
