//! What the instructions inside an ability's effect need, each found by walking the whole effect.
//!
//! Implements: none. Finds which records the stores of a game must keep.

use super::super::keywords::flashback_for_mana;
use super::super::rule_facts::facts_read_by_rule;
use super::super::{Capabilities, Capability};
use super::{keeps_mana, named_capabilities, offered, restriction_capabilities};
use crate::rule_changes::RuleKind;
use core::cell::Cell;
use vellum_card::{DamageInstruction, Effect, TurnEffect};

/// Mana changes, kept mana, skipped untaps, pairing, unattachments, day and night, speed, and
/// effects and designations that end on a change of control, found in one walk of `effect`'s
/// instructions.
pub(super) fn walked_capabilities(effect: &Effect) -> Capabilities {
    let walked = Cell::new(Capabilities::NONE);
    effect.any(&|instruction| {
        if let Effect::ChangeMana { change, .. } = instruction {
            walked.set(walked.get() | super::super::mana_change_capabilities(change));
        } else if let Effect::Search { filter, .. } = instruction
            && filter.reads_this_colors()
        {
            // "Shares a color with this planeswalker", whose cost may have taken its last loyalty
            // counter (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsSourceStats.bit());
        } else if let Effect::Keyword(
            vellum_card::KeywordEffect::NoteManaSpent
            | vellum_card::KeywordEffect::NoteManaAmountSpent,
        ) = instruction
        {
            walked.set(walked.get() | Capability::ColorsSpent.bit());
        } else if matches!(
            instruction,
            Effect::SkipNextUntap(_)
                | Effect::Keyword(vellum_card::KeywordEffect::NextTime(
                    vellum_card::effect::NextTime::KeepTapped(..)
                        | vellum_card::effect::NextTime::KeepAllTapped(..)
                        | vellum_card::effect::NextTime::TapAndSkipUntapOf { .. }
                        | vellum_card::effect::NextTime::SkipUntapOf { .. }
                        | vellum_card::effect::NextTime::SkipUntaps { .. }
                        | vellum_card::effect::NextTime::ReturnAsYouUntap(_)
                ))
        ) {
            walked.set(walked.get() | Capability::SkipsUntap.bit());
        } else if replaces_destruction(instruction) {
            // Which of several shields applies is a choice (see CR 616.1).
            walked.set(walked.get() | Capability::ReplacesDestruction.bit());
        } else if let Effect::ReplaceDamage {
            rewrite: vellum_card::Rewrite::MayBeDealtToYou,
            ..
        } = instruction
        {
            walked.set(
                walked.get()
                    | Capability::GrantsDamageReplacement.bit()
                    | Capability::GatherDamage.bit()
                    | Capability::MayTakeDamage.bit(),
            );
        } else if let Effect::ReplaceDamage {
            rewrite:
                vellum_card::Rewrite::DealtTo(_)
                | vellum_card::Rewrite::RedirectNext { .. }
                | vellum_card::Rewrite::RedirectNextEvent { .. }
                | vellum_card::Rewrite::RedirectAllFrom { .. }
                | vellum_card::Rewrite::RedirectNextToController { .. }
                | vellum_card::Rewrite::RedirectAllToController
                | vellum_card::Rewrite::DealtToPlayer(_)
                | vellum_card::Rewrite::AlsoDealtToController
                | vellum_card::Rewrite::RemoveCountersInstead(_)
                | vellum_card::Rewrite::DestroyInsteadOnce,
            ..
        } = instruction
        {
            // See CR 616.1. The player chooses the order even with no static replacement
            // in the game. One source may deal its damage to several creatures at once.
            walked.set(
                walked.get()
                    | Capability::GrantsDamageReplacement.bit()
                    | Capability::GatherDamage.bit(),
            );
        } else if let Effect::ReplaceDamage {
            rewrite: vellum_card::Rewrite::SetDamage(_) | vellum_card::Rewrite::MultiplyNext { .. },
            ..
        }
        | Effect::ReplaceDamage {
            matching:
                vellum_card::DamageMatch {
                    to: Some(vellum_card::Recipients::Permanents(_)),
                    ..
                },
            rewrite: vellum_card::Rewrite::Multiply(_),
            ..
        } = instruction
        {
            // See CR 616.1. A shield applied before or after it leaves other damage.
            walked.set(walked.get() | Capability::GrantsDamageReplacement.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::Pair { .. }) = instruction {
            walked.set(walked.get() | Capability::Soulbond.bit());
        } else if let Effect::Keyword(
            vellum_card::KeywordEffect::Combat(
                vellum_card::CombatEffect::MoveBlocker { .. }
                | vellum_card::CombatEffect::MayMoveBlocker { .. }
                | vellum_card::CombatEffect::RemoveFromCombatUnblocking(_),
            ),
        ) = instruction
        {
            walked.set(
                walked.get()
                    | Capability::ReadsEarlierBlocks.bit()
                    | Capability::BlockDeclarationRules.bit(),
            );
        } else if let Effect::Keyword(vellum_card::KeywordEffect::Ante(
            vellum_card::AnteEffect::ExchangeOwnership { .. },
        )) = instruction
        {
            // Which cards the source that its own ability sacrificed was
            // (`State::follow_cards_of`).
            walked.set(walked.get() | Capability::ReadsSourceStats.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::Endure { objects, .. }) =
            instruction
        {
            // Who last controlled a permanent that left creates its token (see CR 701.63a).
            if *objects == vellum_card::Objects::This {
                walked.set(walked.get() | Capability::ReadsSourceStats.bit());
            } else if *objects == vellum_card::Objects::TriggeredOn {
                walked.set(walked.get() | Capability::ReadsTriggeringController.bit());
            }
        } else if let Effect::CreateCopies {
            of: vellum_card::Objects::TriggeredOn | vellum_card::Objects::TriggeringSpellTarget,
            ..
        }
        | Effect::BecomeCopy {
            of: vellum_card::Objects::TriggeredOn,
            ..
        } = instruction
        {
            // What it triggered on may have left by then (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsTriggeringController.bit());
        } else if let Effect::BecomeCopy {
            of: vellum_card::Objects::This,
            ..
        } = instruction
        {
            // The source copied may have left by then (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsSourceStats.bit());
        } else if let Effect::Unattach(_) = instruction {
            // An unattached Equipment's state-based checks (see CR 704.5n).
            walked.set(walked.get() | Capability::AttachmentStateChecks.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::MayPayToEnd(_)) = instruction {
            // What made a creature an Aura can end while it is attached, and a creature attached to
            // an object becomes unattached (see CR 704.5p).
            walked.set(walked.get() | Capability::AttachmentStateChecks.bit());
        } else if let Effect::ChangeSpeed { .. } = instruction {
            // Speed is kept among the player marks (see CR 702.179c).
            walked.set(walked.get() | Capability::Speed.bit() | Capability::PlayerMarks.bit());
        } else if let Effect::RingTempts(_) = instruction {
            // A Ring-bearer stops being one once another player controls it (see CR 701.54a).
            walked.set(walked.get() | Capability::BoundDurations.bit());
        } else if let Effect::Damage(DamageInstruction::PreventDamage {
            prevention:
                vellum_card::Prevention::NextTimeThisCombat | vellum_card::Prevention::AllThisCombat,
            ..
        }) = instruction
        {
            // The shield ends as the combat phase does.
            walked.set(walked.get() | Capability::BoundDurations.bit());
        } else if let Effect::Damage(DamageInstruction::PreventDamage {
            prevention:
                vellum_card::Prevention::AllThen(_)
                | vellum_card::Prevention::NextTimeThen(_)
                | vellum_card::Prevention::NextTimeDealtBack
                | vellum_card::Prevention::NextTimeDealtBackIf(_),
            ..
        }) = instruction
        {
            // See CR 616.1. What follows makes the order matter beside another prevention, even
            // with no static replacement in the game.
            walked.set(walked.get() | Capability::GrantsDamageReplacement.bit());
        } else if keeps_mana(instruction) {
            // The markers of kept mana are entries of the pool's
            // mana that remembers (`crate::mana_memory`).
            walked.set(walked.get() | Capability::RemembersMana.bit());
        } else if let Some(restriction) = instruction.restricted_mana() {
            // "Spend this mana only to activate abilities", of the mana an instruction adds,
            // kept as steps and phases end (`ManaGain::KeptRestricted`) or not.
            walked.set(walked.get() | restriction_capabilities(restriction));
        } else if let Effect::Turn(TurnEffect::AdditionalPhases { only: Some(_), .. })
        | Effect::Keyword(vellum_card::KeywordEffect::CombatOnly(_)) = instruction
        {
            // The added phase's restriction ends as that combat phase does.
            walked.set(walked.get() | Capability::BoundDurations.bit());
        } else if let Effect::ItBecomes(_) = instruction {
            // Day and night are kept among the player marks (see CR 732.2).
            walked.set(walked.get() | Capability::DayNight.bit() | Capability::PlayerMarks.bit());
        }
        if let Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } = instruction {
            walked.set(walked.get() | offered(terms));
        }
        // Harmonize is cast from a graveyard, and taps a creature its caster chooses with the
        // cost, which a printed one's capabilities say (`capability::face`).
        if let Effect::GainGraveyardCast {
            keyword: vellum_card::GraveyardKeyword::Harmonize,
            ..
        } = instruction
        {
            walked.set(
                walked.get()
                    | Capability::UsesPermanentToCast.bit()
                    | Capability::GivesHarmonize.bit(),
            );
        }
        if let Effect::GainGraveyardCast {
            keyword:
                vellum_card::GraveyardKeyword::Flashback(vellum_card::FlashbackCost::Mana(cost)),
            ..
        } = instruction
        {
            walked.set(walked.get() | flashback_for_mana(*cost));
        }
        walked.set(
            walked.get() | next_spell_capabilities(instruction) | named_capabilities(instruction),
        );
        // Whether the spell given rebound was cast from a hand is asked as it resolves (see
        // CR 702.88a), and the spell's own face does not say that it will be.
        if let Effect::OnStack(vellum_card::StackEffect::GainsRebound(_)) = instruction {
            walked.set(
                walked.get()
                    | Capability::RemembersCast.bit()
                    | Capability::RemembersCastZone.bit(),
            );
        }
        if matches!(instruction, Effect::Choice(choice) if choice.asks_secret_numbers()) {
            walked.set(walked.get() | Capability::SecretNumbers.bit());
        }
        if matches!(instruction, Effect::Choice(choice) if choice.asks_in_secret()) {
            walked.set(walked.get() | Capability::SecretVotes.bit());
        }
        if matches!(
            instruction,
            Effect::Keyword(vellum_card::KeywordEffect::Designation(
                vellum_card::DesignationEffect::GoadNamedHere
            ))
        ) {
            // The names chosen for the source are read once it has left too (see CR 608.2h).
            walked.set(
                walked.get() | Capability::ReadsChosen.bit() | Capability::SameName.bit(),
            );
        }
        walked.set(walked.get() | damage_capabilities(instruction));
        if matches!(
            instruction,
            Effect::Choice(vellum_card::ChoiceEffect::GuessUnused { .. })
        ) {
            walked.set(walked.get() | Capability::SecretNumbers.bit());
        }
        if let Effect::Bring(vellum_card::Bring::SizedTokensOfChosen(_)) = instruction {
            // The token's color and type are read from what the source chose (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsChosen.bit());
        }
        // The rules read where such a spell goes as it resolves where they read buyback.
        if let Effect::OnStack(
            vellum_card::StackEffect::PlotAsResolves(_)
            | vellum_card::StackEffect::ExileAndReturnAtEndStep(_)
            | vellum_card::StackEffect::ExileOnResolveWith(..)
            | vellum_card::StackEffect::SuspendAsResolves(..)
            | vellum_card::StackEffect::MayExileLinkedAsResolves(_),
        )
        | Effect::Keyword(vellum_card::KeywordEffect::ExileOnResolve(_)) = instruction
        {
            walked.set(walked.get() | Capability::RemembersCast.bit());
        }
        walked.set(walked.get() | permission_capabilities(instruction));
        if let Some((duration, terms)) = instruction.permitted_terms() {
            if terms.free && terms.max_casts.is_some() {
                // The free cast is offered beside one that another permission allows for its cost.
                walked.set(walked.get() | Capability::AlternativeCostRule.bit());
            }
            if terms.waterbends_mana_value {
                // The spell's caster may tap artifacts and creatures for it (see CR 701.67a).
                walked.set(walked.get() | Capability::PaysWithObjects.bit());
            }
            let any_mana = Capabilities::when(
                terms.any_mana || terms.any_color || terms.colorless_any_color,
                Capability::AnyTypeMana,
            );
            let until = Capabilities::when(
                duration == vellum_card::Duration::UntilAnotherExiledWithThis,
                Capability::UntilAnotherExiled,
            );
            // The rules offer such a cast where they offer one a permanent asks life for.
            let for_life = if terms.pay_life_mana_value {
                Capability::AlternativeCostRule.bit() | Capability::CastsExiled.bit()
            } else {
                Capabilities::NONE
            };
            walked.set(walked.get() | any_mana | until | for_life);
        }
        // "It becomes a legendary creature named Mileva, the Stalwart", or "return this card to
        // the battlefield. She's a land named Moon" (see CR 612.8).
        if (instruction.modifications().iter()).any(|m| m.sets_name().is_some()) {
            walked.set(walked.get() | Capability::SetsNames.bit());
        }
        // A permanent with exchanged text has abilities of a face that is not its own, as a merged
        // permanent has.
        if matches!(instruction, Effect::ExchangeRulesText(..)) {
            walked.set(walked.get() | Capability::Merges.bit());
        }
        if let Effect::Modify { duration, .. }
        | Effect::ModifyByChoice(vellum_card::effect::ByChoice { duration, .. })
        | Effect::ChangeText { duration, .. }
        | Effect::ExchangeRulesText(_, _, duration)
        | Effect::ChangeRule { duration, .. }
        | Effect::ChangeMana { duration, .. }
        | Effect::ReplaceDamage { duration, .. }
        | Effect::ReplaceUntil { duration, .. }
        | Effect::BecomeCopy { duration, .. }
        | Effect::PermitCast { duration, .. }
        | Effect::PermitCastFreeFor { duration, .. } = instruction
        {
            let changes_control = (instruction.modifications().iter()).any(|m| {
                matches!(
                    m,
                    vellum_card::Modification::Control | vellum_card::Modification::ControlBy(_)
                )
            });
            walked.set(walked.get() | duration_capabilities(*duration, changes_control));
        }
        // A requirement on a creature waits for its controller's next turn to begin.
        if let Effect::ChangeRule { rule, duration } = instruction
            && *duration == vellum_card::Duration::DuringTheirNextTurn
            && rule.what.awaits_controllers_turn()
        {
            walked.set(walked.get() | Capability::BoundDurations.bit());
        }
        false
    });
    walked.get()
}

/// What a game needs for an instruction that permits a cast, beyond what its terms and duration say.
fn permission_capabilities(instruction: &Effect) -> Capabilities {
    // The rules offer a free cast where they offer one a rule change allows.
    let free = Capabilities::when(
        matches!(instruction, Effect::PermitCastFreeFor { .. }),
        Capability::AlternativeCostRule,
    );
    let exiled_later = Capabilities::when(
        matches!(
            instruction,
            Effect::PermitCast {
                cards: vellum_card::Objects::ExiledWithThis,
                ..
            } | Effect::PermitCastFreeFor {
                cards: vellum_card::Objects::ExiledWithThis,
                ..
            }
        ),
        Capability::PermitsExiledLater,
    );
    free | exiled_later
}

/// Whether `instruction` puts up a shield against destruction.
fn replaces_destruction(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::RegenerateThen(_)
            | Effect::Keyword(vellum_card::KeywordEffect::NextTime(
                vellum_card::effect::NextTime::SurviveDestruction(_)
            ))
    )
}

/// What a game needs for an instruction that reads who cast what and the damage it dealt, or that
/// shields against what a targeting spell or ability causes.
fn damage_capabilities(instruction: &Effect) -> Capabilities {
    if let Effect::Choice(vellum_card::ChoiceEffect::DealHalfOfSpellsDamage { .. }) = instruction {
        return Capability::NotesSpellsCast.bit()
            | Capability::TracksSpellCasts.bit()
            | Capability::DamageBySource.bit();
    }
    Capabilities::when(
        matches!(
            instruction,
            Effect::Damage(DamageInstruction::PreventDamage {
                prevention: vellum_card::Prevention::CausedByTargeting,
                ..
            })
        ),
        Capability::ShieldsReadTargets,
    )
}

/// What a game needs for an instruction about the next spell a player casts: the mark is taken off
/// the player as that spell becomes cast, or stops lowering its cost, and one that gives the spell delve, convoke or improvise
/// lets it be paid for with objects. One that is put into a hand as it resolves is marked for that.
fn next_spell_capabilities(instruction: &Effect) -> Capabilities {
    if let Effect::ChangeRule { rule, .. } = instruction {
        return Capabilities::when(
            matches!(
                rule.what,
                vellum_card::Governed::SpellCosts { change, .. } if change.is_of_the_next_spell()
            ),
            Capability::ProtectsNextSpell,
        );
    }
    let Effect::Keyword(keyword) = instruction else {
        return Capabilities::NONE;
    };
    let gives = matches!(
        keyword,
        vellum_card::KeywordEffect::NextSpell(vellum_card::NextSpellEffect::NextSpellHas(..))
    );
    let protects = matches!(
        keyword,
        vellum_card::KeywordEffect::NextSpell(
            vellum_card::NextSpellEffect::NextSpellCantBeCountered(_)
                | vellum_card::NextSpellEffect::NextSpellCostsLess(..)
                | vellum_card::NextSpellEffect::NextSpellReduction(_)
                | vellum_card::NextSpellEffect::NextSpellLifeCost
                | vellum_card::NextSpellEffect::NextSpellMayFlash(_)
                | vellum_card::NextSpellEffect::NextSpellFree(..)
        )
    );
    let life_cost = matches!(
        keyword,
        vellum_card::KeywordEffect::NextSpell(vellum_card::NextSpellEffect::NextSpellLifeCost)
    );
    // The rules read where the spell goes as it resolves where they read buyback.
    let returns = matches!(
        keyword,
        vellum_card::KeywordEffect::NextResolveToHand { .. }
    );
    Capabilities::when(gives || protects || returns, Capability::ProtectsNextSpell)
        | Capabilities::when(returns, Capability::RemembersCast)
        | Capabilities::when(gives, Capability::PaysWithObjects)
        | Capabilities::when(life_cost, Capability::KeyedCostRule)
        | Capabilities::when(life_cost, Capability::AlternativeCostRule)
        | Capabilities::when(life_cost, Capability::LifeForManaValue)
        | super::super::given_costs::next_spell_storm(keyword)
        | super::super::given_costs::next_spell_cascade(keyword)
}

/// What a game needs for an effect that lasts for `duration`. "Until you lose control", "for as long
/// as [this permanent] ..." (see CR 611.2b) and "until end of combat" (see CR 500.5a) end at
/// state-based checks or as the phase ends, and "until the next end step" as any end step begins.
fn duration_capabilities(duration: vellum_card::Duration, changes_control: bool) -> Capabilities {
    use vellum_card::Duration;
    Capabilities::when(
        matches!(
            duration,
            Duration::WhileControlled
                | Duration::WhileSource(_)
                | Duration::WhileSameController
                | Duration::WhileAffectedHas(_)
                | Duration::WhileAffectedTapped
                | Duration::WhileAffectedMatches(_)
                | Duration::WhileSourceTappedAnd(_)
                | Duration::WhileAttachedToIt(_)
                | vellum_card::Duration::WhileTapped(_)
                | Duration::EndOfCombat
                | Duration::ControllersNextCombat
        ),
        Capability::BoundDurations,
    ) | super::super::super::affected_durations::noted(duration, changes_control)
        | Capabilities::when(
            duration == Duration::UntilNextEndStep,
            Capability::UntilNextEndStep,
        )
        | Capabilities::when(
            matches!(
                duration,
                Duration::UntilYourNextUpkeep | Duration::UntilEndOfYourNextUpkeep
            ),
            Capability::UntilYourNextUpkeep,
        )
        | Capabilities::when(
            duration == Duration::EndOfNextTurn,
            Capability::EndsWithNextTurn,
        )
        | Capabilities::when(
            matches!(duration, Duration::ThroughNextCombat(_)),
            Capability::EndsWithNextTurnsCombat,
        )
        | Capabilities::when(
            matches!(duration, Duration::UntilTheirNextUntapStep(_)),
            Capability::UntilNextUntapStep,
        )
        | super::super::turn_facts::that_combat(duration)
}

/// The capabilities needed by the rule changes `effect` makes: a combat requirement or
/// restriction, and the facts a rule change reads.
pub(super) fn rule_change_capabilities(effect: &Effect) -> Capabilities {
    let mut found = Capabilities::NONE;
    if effect.any(&|instruction| {
        matches!(instruction, Effect::ChangeRule { rule, .. }
            if RuleKind::of(rule).is_ok_and(RuleKind::is_combat))
            || matches!(
                instruction,
                Effect::Goad(_)
                    | Effect::Keyword(vellum_card::KeywordEffect::Designation(
                        vellum_card::DesignationEffect::GoadNamedHere
                    ))
            )
            || (instruction.shared_rules().iter())
                .any(|rule| RuleKind::of(rule).is_ok_and(RuleKind::is_combat))
    }) {
        found |= Capability::CombatRequirements.bit();
    }
    let facts = Cell::new(Capabilities::NONE);
    effect.any(&|instruction| {
        if let Effect::ChangeRule { rule, .. } = instruction {
            facts.set(facts.get() | facts_read_by_rule(rule));
        }
        for rule in instruction.shared_rules() {
            facts.set(facts.get() | facts_read_by_rule(rule));
        }
        // The spell cast under the permission reads it as a change of its own.
        if (instruction.permitted_terms()).is_some_and(|(_, terms)| terms.of_its_spell().is_some())
        {
            facts.set(facts.get() | Capability::SelfCostReduction.bit());
        }
        false
    });
    found | facts.get()
}
