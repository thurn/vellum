//! The capabilities that the instructions of a spell or ability need.
//!
//! Implements: none. Finds the mechanics a game's effects can use.

use core::cell::Cell;
use vellum_card::{
    Behavior, CostPart, Effect, Governed, ManaGain, ManaRestriction, Objects, Recipients, Rider,
    RuleChange,
};

use super::keywords::keyword_grants;
use super::rule_facts::facts_read_by_rule;
use super::{Capabilities, Capability};
use crate::rule_changes::RuleKind;

/// Whether `instruction` divides damage or counters with a total that can require a share choice.
fn is_multi_share_divided(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::DealDamage {
            amount: vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Of(_),
                ..
            },
            ..
        } | Effect::AddCounters {
            count: vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Of(_),
                ..
            },
            ..
        } | Effect::PreventDamage {
            prevention: vellum_card::Prevention::NextAmount(vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Of(_),
                ..
            }),
            ..
        }
    )
}

/// What a look that takes a card of each type among the spells cast this turn needs kept.
fn cast_types_read(effect: &Effect) -> Capabilities {
    let by_cast_type = |instruction: &Effect| {
        matches!(
            instruction,
            Effect::Dig {
                take: vellum_card::Taken::OneOfEachCastNoncreatureType,
                ..
            }
        )
    };
    if effect.any(&by_cast_type) {
        Capability::NoncreatureSpellTypesCast.bit()
    } else {
        Capabilities::NONE
    }
}

/// The capabilities needed by the instructions a spell or ability can carry out.
pub(super) fn body_capabilities(body: Behavior) -> Capabilities {
    match body {
        Behavior::Data(effect) => {
            let mut found = cast_types_read(effect) | super::turn_facts::of_combats(effect);
            if effect.any(&|instruction| is_multi_share_divided(instruction)) {
                found |= Capability::DividesDamage.bit();
            }
            if effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::ExileUntil {
                        matching: vellum_card::ExileMatch::SharesTypeWithTriggeringSpell,
                        ..
                    }
                )
            }) {
                found |= Capability::ReadsDepartedTriggeringSpell.bit();
            }
            // A card exiled face down has no characteristics (see CR 406.3a), which the reads
            // of an object off the battlefield ask only in a game with this bit.
            if effect.any(&exiles_face_down) {
                found |= Capability::OtherZoneCharacteristics.bit();
            }
            // An offered sideboard card has an object only while it may be played, so cleanup and
            // each play look for those to withdraw.
            if effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Bring(
                        vellum_card::Bring::PlayFromOutsideThisTurn
                            | vellum_card::Bring::CastAnyNumberFromOutsideFree { .. }
                    )
                )
            }) {
                found |= Capability::OffersSideboard.bit();
            }
            if effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::AddPlayerCounters { .. }
                        | Effect::RemoveAllCountersFrom(
                            Recipients::Players(_) | Recipients::Both(..)
                        )
                        | Effect::Choice(
                            vellum_card::ChoiceEffect::DuplicateCounterKind {
                                to: Recipients::Players(_) | Recipients::Both(..),
                            }
                            | vellum_card::ChoiceEffect::AddEachCounterKind {
                                to: Recipients::Players(_) | Recipients::Both(..),
                            }
                        )
                        | Effect::Proliferate
                        | Effect::MayPayAnyLife { .. }
                        | Effect::MayPayAnyCounters { .. }
                ) || matches!(instruction, Effect::MayPay { cost, .. } | Effect::Unless { cost, .. } | Effect::UnlessAny { cost, .. }
                    if cost.parts().iter().any(super::facts::is_counter_payment))
            }) {
                found |= Capability::PlayerCounters.bit();
            }
            found |= Capabilities::when(
                effect.any(&|instruction| {
                    matches!(instruction, Effect::MayPay { cost, .. }
                        if cost.parts().iter().any(CostPart::processes))
                }),
                Capability::ProcessesExiled,
            );
            // Ninjutsu's "put this card onto the battlefield ... attacking" the same player or
            // planeswalker as the creature its cost returned, which paying the cost remembers.
            if effect.enters_attacking_what_cost_attacked() {
                found |= Capability::Ninjutsu.bit();
            }
            if copies_itself(effect) {
                found |= Capability::ReadsDepartedSpell.bit();
            }
            // A spell countered before the trigger it made resolves is still copied, whether
            // that trigger copies it, has a permanent become a copy of it or carries it to a
            // reflexive ability that does.
            if copies_triggering_spell(effect) {
                found |= Capability::ReadsDepartedTriggeringSpell.bit();
            }
            // A card cast face down is turned face up as a morph is, and is told apart from
            // other face-down objects the same way; so is a manifested or cloaked one, and one
            // turned face down on the battlefield or returned to it face down.
            if effect.any(&puts_face_down) {
                found |= Capability::Morph.bit();
            }
            if effect
                .any(&|instruction| matches!(instruction, Effect::MayCast { within_x: true, .. }))
            {
                found |= Capability::SpentOnX.bit();
            }
            found |= walked_capabilities(effect);
            if effect.any(&changes_turn_structure) {
                found |= Capability::TurnStructure.bit();
            }
            found |= rule_change_capabilities(effect);
            let granted = Cell::new(Capabilities::NONE);
            effect.any(&|instruction| {
                granted.set(granted.get() | keyword_grants(instruction.modifications()));
                false
            });
            found | granted.get()
        }
        Behavior::Custom(body) if body.says().changes_turn_structure => {
            Capability::TurnStructure.bit()
        }
        Behavior::Custom(_) => Capabilities::NONE,
    }
}

/// Whether `instruction` adds mana that isn't lost as steps and phases end.
fn keeps_mana(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::Mana(ManaGain::Kept { .. } | ManaGain::KeptInColors(_))
    ) || matches!(instruction, Effect::Mana(ManaGain::OfOneColor { terms, .. }) if terms.kept.is_some())
}

/// What mana under `restriction` needs: the pool's entries that remember it, and where a spell
/// was cast from if the restriction asks, which the payment for a spell on the stack reads, and
/// what the keywords it gives a spell need.
pub(super) fn restriction_capabilities(restriction: &ManaRestriction) -> Capabilities {
    Capability::RemembersMana.bit()
        | Capabilities::when(
            restriction.from != vellum_card::ZoneSet::ALL,
            Capability::RemembersCastZone,
        )
        | match restriction.rider {
            Some(Rider::Gains { modifications, .. }) => keyword_grants(modifications),
            Some(Rider::WheneverCast { .. }) => Capability::MarksMana.bit(),
            Some(
                Rider::Rule(_)
                | Rider::RuleFor { .. }
                | Rider::Triggers { .. }
                | Rider::EntersWithCounters { .. }
                | Rider::EntersWithCountersBy { .. },
            )
            | None => Capabilities::NONE,
        }
}

/// Whether `instruction` has its controller choose a source, whose damage is dealt to something else.
fn redirects_a_chosen_source(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::ReplaceDamage {
            rewrite: vellum_card::Rewrite::RedirectNext {
                choose_source: true,
                ..
            } | vellum_card::Rewrite::RedirectNextEvent {
                choose_source: true,
                ..
            } | vellum_card::Rewrite::RedirectAllFrom { .. },
            ..
        }
    )
}

/// Whether `objects` are the permanents that a filter accepts, "other creatures" among them, which one
/// prevention shield covers as damage would be dealt.
fn names_battlefield_group(objects: &Objects) -> bool {
    let group = if let Objects::Other(of) = objects {
        of
    } else {
        objects
    };
    matches!(
        group,
        Objects::All {
            zone: vellum_card::Zone::Battlefield,
            ..
        } | Objects::InZoneOf {
            zone: vellum_card::Zone::Battlefield,
            ..
        }
    )
}

/// The capability that `instruction` needs by being in the game at all: a card given an ability or
/// suspend, a creature type noted for its source, or a prevention shield or redirection that asks
/// what a source of damage is, a permanent that has left included. Even an unrestricted choice needs a departed token's
/// last known name once its slot is empty.
fn named_capabilities(instruction: &Effect) -> Capabilities {
    let prevents_by = matches!(
        instruction,
        Effect::PreventDamage { prevention, .. } if prevention.covers_each_source()
    ) || matches!(instruction, Effect::PreventDamage { from: Some(_), .. })
        || redirects_a_chosen_source(instruction)
        || matches!(
            // The spell that made the shield is a source of damage after it has left the stack.
            instruction,
            Effect::PreventDamage {
                prevention: vellum_card::Prevention::Next(_)
                    | vellum_card::Prevention::NextAmount(_),
                then: Some(_),
                ..
            }
        )
        || matches!(
            instruction,
            Effect::PreventDamage {
                to: Recipients::Permanents(objects) | Recipients::Both(_, objects),
                side: vellum_card::PreventSide::By | vellum_card::PreventSide::ToAndBy,
                combat_only: false,
                ..
            } if names_battlefield_group(objects)
        );
    let gives_ability = matches!(instruction, Effect::GrantCardAbility(_));
    let gives_suspend = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::GainSuspend(_))
    );
    let gives_in_exile = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::GainInExile(_))
    );
    let links_tokens = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::LinkExiled { .. })
    );
    let cipher = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::Cipher)
    );
    let haunt = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::Haunt)
    );
    let copies_to_enter = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::EnterAsCopyOf(_))
    );
    // Where effects of several players may take a creature, its would-be controller chooses one.
    let enters_under = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::EntersUnder(_))
    );
    // As for a static ability, the floor reads the life that all the damage dealt at one time has
    // a player lose and gain.
    let floors_life = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::DamageLifeFloor(_))
    );
    let notes_for_source = matches!(
        instruction,
        Effect::Choice(vellum_card::ChoiceEffect::NoteUnnotedCreatureType)
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::ForLinkedPlayer(_)
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
    );
    let linked_inner = if let Effect::ForLinkedPlayer(inner) = instruction {
        walked_capabilities(inner)
    } else {
        Capabilities::NONE
    };
    let watches_damage = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::RepeatDamageWatch(..))
    );
    let per_counter = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::DelayForCountersPut(_))
    );
    let throws_onto_tokens = matches!(instruction,
        Effect::Throw(throw) if throw.onto != vellum_card::prelude::nontoken()
    );
    Capabilities::when(watches_damage, Capability::DamageTriggersReadSource)
        | linked_inner
        | Capabilities::when(prevents_by, Capability::ShieldsReadSource)
        | Capabilities::when(throws_onto_tokens, Capability::ThrowsOntoTokens)
        | Capabilities::when(notes_for_source, Capability::NotesForSource)
        | Capabilities::when(floors_life, Capability::DamageLifeFloor)
        | Capabilities::when(floors_life, Capability::GatherDamage)
        | Capabilities::when(copies_to_enter, Capability::CopiesToEnter)
        | Capabilities::when(copies_to_enter || enters_under, Capability::ChoosesAsEnters)
        | Capabilities::when(gives_ability, Capability::GivesCardAbilities)
        | Capabilities::when(gives_suspend, Capability::GivesSuspend)
        | Capabilities::when(links_tokens, Capability::LinksTokens)
        | Capabilities::when(cipher, Capability::HasCipher)
        | Capabilities::when(haunt, Capability::Haunts)
        | Capabilities::when(per_counter, Capability::NotesCountersPut)
        | Capabilities::when(gives_in_exile, Capability::GivesExiledTriggers)
}

/// Mana changes, kept mana, skipped untaps, pairing, unattachments, day and night, speed, and
/// effects and designations that end on a change of control, found in one walk of `effect`'s
/// instructions.
#[allow(
    clippy::too_many_lines,
    reason = "one test for each instruction the game keeps something for"
)]
fn walked_capabilities(effect: &Effect) -> Capabilities {
    let walked = Cell::new(Capabilities::NONE);
    effect.any(&|instruction| {
        if let Effect::ChangeMana { change, .. } = instruction {
            walked.set(walked.get() | super::mana_change_capabilities(change));
        } else if let Effect::Search { filter, .. } = instruction
            && filter.reads_this_colors()
        {
            // "Shares a color with this planeswalker", whose cost may have taken its last loyalty
            // counter (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsSourceStats.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::NoteManaSpent) = instruction {
            walked.set(walked.get() | Capability::ColorsSpent.bit());
        } else if matches!(
            instruction,
            Effect::SkipNextUntap(_)
                | Effect::Keyword(vellum_card::KeywordEffect::NextTime(
                    vellum_card::effect::NextTime::KeepTapped(..)
                        | vellum_card::effect::NextTime::KeepAllTapped(..)
                        | vellum_card::effect::NextTime::TapAndSkipUntapOf { .. }
                        | vellum_card::effect::NextTime::SkipUntapOf { .. }
                ))
        ) {
            walked.set(walked.get() | Capability::SkipsUntap.bit());
        } else if let Effect::ReplaceDamage {
            rewrite:
                vellum_card::Rewrite::DealtTo(_)
                | vellum_card::Rewrite::RedirectNext { .. }
                | vellum_card::Rewrite::RedirectNextEvent { .. }
                | vellum_card::Rewrite::RedirectAllFrom { .. }
                | vellum_card::Rewrite::RedirectNextToController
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
        } = instruction
        {
            // See CR 616.1. A shield applied before or after it leaves other damage.
            walked.set(walked.get() | Capability::GrantsDamageReplacement.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::Pair { .. }) = instruction {
            walked.set(walked.get() | Capability::Soulbond.bit());
        } else if let Effect::Keyword(vellum_card::KeywordEffect::MoveBlocker { .. }) = instruction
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
        } else if let Effect::Unattach(_) = instruction {
            // An unattached Equipment's state-based checks (see CR 704.5n).
            walked.set(walked.get() | Capability::AttachmentStateChecks.bit());
        } else if let Effect::ChangeSpeed { .. } = instruction {
            // Speed is kept among the player marks (see CR 702.179c).
            walked.set(walked.get() | Capability::Speed.bit() | Capability::PlayerMarks.bit());
        } else if let Effect::RingTempts(_) = instruction {
            // A Ring-bearer stops being one once another player controls it (see CR 701.54a).
            walked.set(walked.get() | Capability::BoundDurations.bit());
        } else if let Effect::PreventDamage {
            prevention: vellum_card::Prevention::NextTimeThisCombat,
            ..
        } = instruction
        {
            // The shield ends as the combat phase does.
            walked.set(walked.get() | Capability::BoundDurations.bit());
        } else if let Effect::PreventDamage {
            prevention: vellum_card::Prevention::AllThen(_),
            ..
        } = instruction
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
        } else if let Effect::AdditionalPhases { only: Some(_), .. } = instruction {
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
        if let Effect::Bring(vellum_card::Bring::SizedTokensOfChosen(_)) = instruction {
            // The token's color and type are read from what the source chose (see CR 608.2h).
            walked.set(walked.get() | Capability::ReadsChosen.bit());
        }
        // The rules read where such a spell goes as it resolves where they read buyback.
        if let Effect::OnStack(
            vellum_card::StackEffect::PlotAsResolves(_)
            | vellum_card::StackEffect::ExileAndReturnAtEndStep(_),
        ) = instruction
        {
            walked.set(walked.get() | Capability::RemembersCast.bit());
        }
        if let Effect::PermitCastFreeFor { .. } = instruction {
            // The rules offer the free cast where they offer one a rule change allows.
            walked.set(walked.get() | Capability::AlternativeCostRule.bit());
        }
        if let Some((duration, terms)) = instruction.permitted_terms() {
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
        if let Effect::Modify { duration, .. }
        | Effect::ModifyByChoice(vellum_card::effect::ByChoice { duration, .. })
        | Effect::ChangeText { duration, .. }
        | Effect::ChangeRule { duration, .. }
        | Effect::ChangeMana { duration, .. }
        | Effect::ReplaceDamage { duration, .. }
        | Effect::ReplaceUntil { duration, .. }
        | Effect::BecomeCopy { duration, .. }
        | Effect::PermitCast { duration, .. }
        | Effect::PermitCastFreeFor { duration, .. } = instruction
        {
            walked.set(walked.get() | duration_capabilities(*duration));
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
    let gives = matches!(keyword, vellum_card::KeywordEffect::NextSpellHas(..));
    let protects = matches!(
        keyword,
        vellum_card::KeywordEffect::NextSpellCantBeCountered(_)
            | vellum_card::KeywordEffect::NextSpellCostsLess(..)
            | vellum_card::KeywordEffect::NextSpellMayFlash(_)
            | vellum_card::KeywordEffect::NextSpellFree(..)
    );
    // The rules read where the spell goes as it resolves where they read buyback.
    let returns = matches!(
        keyword,
        vellum_card::KeywordEffect::NextResolveToHand { .. }
    );
    Capabilities::when(gives || protects || returns, Capability::ProtectsNextSpell)
        | Capabilities::when(returns, Capability::RemembersCast)
        | Capabilities::when(gives, Capability::PaysWithObjects)
        | super::given_costs::next_spell_storm(keyword)
}

/// What a game needs for an effect that lasts for `duration`. "Until you lose control", "for as long
/// as [this permanent] ..." (see CR 611.2b) and "until end of combat" (see CR 500.5a) end at
/// state-based checks or as the phase ends, and "until the next end step" as any end step begins.
fn duration_capabilities(duration: vellum_card::Duration) -> Capabilities {
    use vellum_card::Duration;
    Capabilities::when(
        matches!(
            duration,
            Duration::WhileControlled
                | Duration::WhileSource(_)
                | Duration::WhileAffectedHas(_)
                | Duration::WhileAffectedTapped
                | Duration::WhileAffectedMatches(_)
                | Duration::WhileAttachedToIt(_)
                | Duration::EndOfCombat
                | Duration::ControllersNextCombat
        ),
        Capability::BoundDurations,
    ) | super::super::affected_durations::noted(duration)
        | Capabilities::when(
            duration == Duration::UntilNextEndStep,
            Capability::UntilNextEndStep,
        )
        | Capabilities::when(
            duration == Duration::UntilYourNextUpkeep,
            Capability::UntilYourNextUpkeep,
        )
        | super::turn_facts::that_combat(duration)
}

/// The capabilities needed by the rule changes `effect` makes: a combat requirement or
/// restriction, and the facts a rule change reads.
fn rule_change_capabilities(effect: &Effect) -> Capabilities {
    let mut found = Capabilities::NONE;
    if effect.any(&|instruction| {
        matches!(instruction, Effect::ChangeRule { rule, .. }
            if RuleKind::of(rule).is_ok_and(RuleKind::is_combat))
            || matches!(instruction, Effect::Goad(_))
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
        if (instruction.permitted_terms())
            .is_some_and(|(_, terms)| terms.costs_more_unless.is_some())
        {
            facts.set(facts.get() | Capability::SelfCostReduction.bit());
        }
        false
    });
    found | facts.get()
}

/// Whether `instruction` adds steps or phases to a turn, ends it or its combat, or skips a step.
fn changes_turn_structure(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
    ) || matches!(instruction, Effect::ChangeRule { rule, .. }
            if rule.what.takes_part_of_turn())
        // "Skip the untap step of that turn", of the extra turn the instruction gives.
        || (instruction.shared_rules().iter())
            .any(|rule| rule.what.takes_part_of_turn())
        || matches!(
            instruction,
            Effect::Keyword(
                vellum_card::KeywordEffect::EndCombatPhase
                    | vellum_card::KeywordEffect::NextTime(
                vellum_card::effect::NextTime::SkipUntapStep(_)
                    | vellum_card::effect::NextTime::SkipDrawStep(_)
                    | vellum_card::effect::NextTime::SkipPhase(..)
                    | vellum_card::effect::NextTime::SkipTurn(_)
            ))
        )
}

/// Whether `effect`, or an instruction it holds, copies the spell its ability triggered on.
fn copies_triggering_spell(effect: &Effect) -> bool {
    effect.any(&|instruction| {
        matches!(
            instruction,
            Effect::CopySpell {
                spells: Objects::TriggeredOn,
                ..
            } | Effect::OnStack(
                vellum_card::StackEffect::CopyTargeting {
                    of: Objects::TriggeredOn,
                    ..
                } | vellum_card::StackEffect::CopyForEachLegal {
                    of: Objects::TriggeredOn,
                    ..
                },
            ) | Effect::BecomeCopy {
                of: Objects::TriggeredOn,
                ..
            } | Effect::Reflexive {
                object: Some(Objects::TriggeredOn),
                ..
            }
        )
    })
}

/// Whether `effect`, or an instruction it holds, copies the spell whose ability it is.
fn copies_itself(effect: &Effect) -> bool {
    effect.any(&|instruction| {
        matches!(
            instruction,
            Effect::CopySpell {
                spells: Objects::This,
                ..
            }
        )
    })
}

/// Whether an instruction exiles cards face down, by itself or as a search or a look at a library does,
/// or exiles permanents in a face-down pile.
fn exiles_face_down(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::Keyword(
            vellum_card::KeywordEffect::ExileFaceDown(_)
                | vellum_card::KeywordEffect::ExileFaceDownLinked(_)
                | vellum_card::KeywordEffect::ExileFaceDownSeenBy { .. }
                | vellum_card::KeywordEffect::ExileFaceDownLinkedSeenBy { .. }
                | vellum_card::KeywordEffect::CloakShuffled(_)
                | vellum_card::KeywordEffect::CloakShuffledTapped(_)
                | vellum_card::KeywordEffect::ManifestShuffled(_)
                | vellum_card::KeywordEffect::Players(
                    vellum_card::PlayersEffect::ExileOpponentTopFaceDown(_)
                )
        ) | Effect::Dig {
            take: vellum_card::Taken::FaceDown(_),
            ..
        } | Effect::Search {
            found: vellum_card::Found::ExileFaceDown,
            ..
        } | Effect::SearchZones {
            found: vellum_card::Found::ExileFaceDown,
            ..
        }
    )
}

/// Whether an instruction casts a card face down ([`vellum_card::CastFace::DownTurnedUpWhenUsed`]),
/// puts one onto the battlefield face down or turns a permanent face down.
fn puts_face_down(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::MayCast {
            face: vellum_card::CastFace::DownTurnedUpWhenUsed,
            ..
        } | Effect::TurnFaceDown(_)
            | Effect::Keyword(
                vellum_card::KeywordEffect::ReturnFaceDown(_)
                    | vellum_card::KeywordEffect::ReturnFaceDownUnder(..)
            )
            | Effect::Choice(vellum_card::ChoiceEffect::ReturnEitherFace(_))
    ) || instruction.turns_face_down(|_| true)
}

/// What a permission to cast or play cards from exile needs, and one to spend mana of any type or color.
pub(super) fn exile_facts(rule: &RuleChange) -> Capabilities {
    Capabilities::when(
        matches!(
            rule.what,
            Governed::CastExiledWithThis { .. }
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::PlayOwnExiledWithThis
                | Governed::PlayOwnExiledThisTurn
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }
        ),
        Capability::CastsExiled,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::PlayExiledFreeOnceOnYourTurn | Governed::PlayLinkedOneSpellPerTurn
        ),
        Capability::AbilityUsedThisTurn,
    ) | Capabilities::when(
        // It is cast for nothing rather than for its mana cost.
        matches!(rule.what, Governed::PlayExiledFreeOnceOnYourTurn),
        Capability::AlternativeCostRule,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::SpendAsAnyColorForAnything
                | Governed::PlayFromExile { any_mana: true, .. }
                | Governed::PlayFromExileOnceEachTurn {
                    any_color: true,
                    ..
                }
                | Governed::PlayExiledWithThis
                | Governed::PlayOpponentLibraryTop {
                    any_color: true,
                    ..
                }
        ),
        Capability::AnyTypeMana,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayFromExileOnceEachTurn { .. }),
        Capability::ReadsExilers,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayOwnExiledThisTurn),
        Capability::ReadsExiledThisTurn,
    )
}

/// What a cast offered on `terms` while an effect resolves needs: mana of any type, counters
/// of its caster, or a lower cost, which is held as that of a player's next spell.
fn offered(terms: &vellum_card::CastTerms) -> Capabilities {
    Capabilities::when(terms.any_mana, Capability::AnyTypeMana)
        | Capabilities::when(terms.costs_less > 0, Capability::ProtectsNextSpell)
        | Capabilities::when(
            terms.counters_for_mana_value.is_some(),
            Capability::PlayerCounters,
        )
}
