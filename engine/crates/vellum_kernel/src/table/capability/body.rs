//! The capabilities that the instructions of a spell or ability need.
//!
//! Implements: none. Finds the mechanics a game's effects can use.

use core::cell::Cell;
use vellum_card::{
    Behavior, CostPart, Effect, Governed, ManaGain, ManaRestriction, Objects, Recipients, Rider,
    RuleChange,
};

use super::keywords::keyword_grants;
use super::{Capabilities, Capability};

mod walked;
use walked::{rule_change_capabilities, walked_capabilities};

/// Whether `instruction` divides damage or counters with a total that can require a share choice.
fn is_multi_share_divided(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::DealDamage {
            amount: vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Carried
                    | vellum_card::DividedTotal::Of(_)
                    | vellum_card::DividedTotal::UpTo(_),
                ..
            },
            ..
        } | Effect::AddCounters {
            count: vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Carried
                    | vellum_card::DividedTotal::Of(_)
                    | vellum_card::DividedTotal::UpTo(_),
                ..
            },
            ..
        } | Effect::PreventDamage {
            prevention: vellum_card::Prevention::NextAmount(vellum_card::Amount::Divided {
                total: vellum_card::DividedTotal::Fixed(3..)
                    | vellum_card::DividedTotal::X
                    | vellum_card::DividedTotal::Carried
                    | vellum_card::DividedTotal::Of(_)
                    | vellum_card::DividedTotal::UpTo(_),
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
                    } | Effect::Choice(vellum_card::ChoiceEffect::NoteUnnotedTypeOf(_))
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
                            vellum_card::ChoiceEffect::Counters(
                                vellum_card::CounterChoice::DuplicateCounterKind {
                                    to: Recipients::Players(_) | Recipients::Both(..),
                                }
                                | vellum_card::CounterChoice::AddEachCounterKind {
                                    to: Recipients::Players(_) | Recipients::Both(..),
                                },
                            )
                        )
                        | Effect::Proliferate
                        | Effect::MayPayAnyLife { .. }
                        | Effect::MayPayAnyCounters { .. }
                        | Effect::DoublePlayerCounters { .. }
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
            if effect.any(&copies_for_other_opponents) {
                found |= Capability::ReadsTriggeringController.bit();
            }
            // A card cast face down is turned face up as a morph is, and is told apart from
            // other face-down objects the same way; so is a manifested or cloaked one, and one
            // turned face down on the battlefield or returned to it face down.
            if effect.any(&puts_face_down) {
                found |= Capability::Morph.bit();
            }
            if effect.any(&reads_amounts_spent) {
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

/// Whether `instruction` reads how much mana of each type was spent.
fn reads_amounts_spent(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::MayCast { within_x: true, .. }
            | Effect::Keyword(vellum_card::KeywordEffect::NoteManaAmountSpent)
    )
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
                | Rider::TriggersThisTurn { .. }
                | Rider::CopyPaidAction { .. }
                | Rider::OfferExileOnResolution { .. }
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
            } | vellum_card::Rewrite::RedirectNextToController {
                choose_source: true,
            } | vellum_card::Rewrite::AlsoDealtToController
                | vellum_card::Rewrite::RedirectAllFrom { .. },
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
            | Effect::OnStack(vellum_card::StackEffect::SuspendAsResolves(..))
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
    let exiled_linked_grant = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::ExileAndGrantCombatCast { .. })
    );
    let ride = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::PhaseOutUntilVisitRoll { .. })
    );
    let haunt = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::Haunt)
    );
    let paradigm = matches!(
        instruction,
        Effect::Keyword(vellum_card::KeywordEffect::Paradigm)
    );
    let copies_to_enter = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::EnterAsCopyOf(_))
    );
    // A die rolled for a cost has its roll to ignore chosen as the cost is paid.
    let ignores_a_die = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::ExtraDieChooseIgnored)
    );
    // Where effects of several players may take a creature, its would-be controller chooses one.
    let enters_under = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.rewrite, vellum_card::Rewrite::EntersUnder(_))
    );
    // "After being cast from exile": the spell remembers it.
    let enters_from_exile = matches!(
        instruction,
        Effect::ReplaceUntil { replacement, .. }
            if matches!(replacement.replaces, vellum_card::Replaced::EntersFromExile(_))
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
        Effect::Choice(
            vellum_card::ChoiceEffect::NoteUnnotedCreatureType
                | vellum_card::ChoiceEffect::NoteUnnotedTypeOf(_)
                | vellum_card::ChoiceEffect::StoreRollResults { .. }
        ) | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::ForLinkedPlayer(_)
            | Effect::LinkChosen
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::Keyword(vellum_card::KeywordEffect::FaceDown(
                vellum_card::FaceDownEffect::MayCastCopyWithNotedName
            ))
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
        | Capabilities::when(ignores_a_die, Capability::ManaReplacementOrder)
        | Capabilities::when(notes_for_source, Capability::NotesForSource)
        | Capabilities::when(floors_life, Capability::DamageLifeFloor)
        | Capabilities::when(floors_life, Capability::GatherDamage)
        | Capabilities::when(enters_from_exile, Capability::RemembersCastZone)
        | Capabilities::when(copies_to_enter, Capability::CopiesToEnter)
        | Capabilities::when(copies_to_enter || enters_under, Capability::ChoosesAsEnters)
        | Capabilities::when(gives_ability, Capability::GivesCardAbilities)
        | Capabilities::when(gives_suspend, Capability::GivesSuspend)
        | Capabilities::when(links_tokens, Capability::LinksTokens)
        | Capabilities::when(cipher, Capability::HasCipher)
        | Capabilities::when(exiled_linked_grant, Capability::ExilesLinkedGrant)
        | Capabilities::when(ride, Capability::PhasesOutUntilRoll)
        | Capabilities::when(haunt, Capability::Haunts)
        | Capabilities::when(paradigm, Capability::Paradigm)
        | Capabilities::when(per_counter, Capability::NotesCountersPut)
        | Capabilities::when(gives_in_exile, Capability::GivesExiledTriggers)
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
                vellum_card::KeywordEffect::Combat(
                    vellum_card::CombatEffect::EndCombatPhase
                        | vellum_card::CombatEffect::PhasesAfterFirst(_)
                )
                    | vellum_card::KeywordEffect::NextTime(
                vellum_card::effect::NextTime::SkipUntapStep(_)
                    | vellum_card::effect::NextTime::SkipDrawStep(_)
                    | vellum_card::effect::NextTime::SkipPhase(..)
| vellum_card::effect::NextTime::SkipPhaseThisTurn(..)
                    | vellum_card::effect::NextTime::SkipTurn(_)
            ))
        )
}

/// Whether `instruction` copies a spell for each opponent other than the one it targets or who
/// controls its target, which may have left.
fn copies_for_other_opponents(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::OnStack(vellum_card::StackEffect::CopyForOtherOpponents)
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
                } | vellum_card::StackEffect::CopyForPaidTargets(_)
                    | vellum_card::StackEffect::CopyForOtherOpponents,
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
            vellum_card::KeywordEffect::ShuffleIntoTop { .. }
                | vellum_card::KeywordEffect::FaceDown(
                    vellum_card::FaceDownEffect::ExileFaceDown(_)
                        | vellum_card::FaceDownEffect::ExileFaceDownLinked(_)
                        | vellum_card::FaceDownEffect::ExileFaceDownSeenBy { .. }
                        | vellum_card::FaceDownEffect::ExileFaceDownLinkedSeenBy { .. }
                        | vellum_card::FaceDownEffect::CloakShuffled(_)
                        | vellum_card::FaceDownEffect::CloakShuffledTapped(_)
                        | vellum_card::FaceDownEffect::ManifestShuffled(_)
                )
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
            | Effect::Keyword(vellum_card::KeywordEffect::FaceDown(
                vellum_card::FaceDownEffect::ReturnFaceDown(_)
                    | vellum_card::FaceDownEffect::ReturnFaceDownUnder(..)
                    | vellum_card::FaceDownEffect::ReturnFaceDownLand { .. }
            ))
            | Effect::Choice(vellum_card::ChoiceEffect::ReturnEitherFace(_))
    ) || instruction.turns_face_down(|_| true)
}

/// What a permission to cast or play cards from exile needs, what a ban on regenerating the creatures
/// that a target damages needs, and one to spend mana of any type or color.
pub(super) fn exile_facts(rule: &RuleChange) -> Capabilities {
    Capabilities::when(
        matches!(
            rule.what,
            Governed::CastExiledWithThis { .. }
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::PlayOneExiledWithThis
                | Governed::CastOneExiledWithThis(_)
                | Governed::PlayOwnedExiledWithThis
                | Governed::CastOncePerType(_)
                | Governed::PlayOwnExiledWithThis
                | Governed::OneForeignCastFromLinkedExile
                | Governed::LinkedPlayOnOwnTurn
                | Governed::PlayOwnExiledThisTurn
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }
                | Governed::PlayFromYourExile { .. }
                | Governed::ControlSearchAndExileFound
        ),
        Capability::CastsExiled,
    ) | Capabilities::when(
        rule.what.is_about_what_the_target_damages(),
        Capability::BansRegenerationByDamage,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::OneForeignCastFromLinkedExile
                | Governed::LinkedPlayOnOwnTurn
        ),
        Capability::AbilityUsedThisTurn,
    ) | Capabilities::when(
        // It is cast for nothing rather than for its mana cost.
        matches!(
            rule.what,
            Governed::PlayExiledFreeOnceOnYourTurn | Governed::CastOncePerType(_)
        ),
        Capability::AlternativeCostRule,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAnyTypeForOneSpell
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::SpendAsAnyColorForAnything
                | Governed::SpendOnlyAs { .. }
                | Governed::SpendColorAsColor { .. }
                | Governed::PlayFromExile { any_mana: true, .. }
                | Governed::PlayFromYourExile { .. }
                | Governed::PlayFromExileOnceEachTurn {
                    any_color: true,
                    ..
                }
                | Governed::PlayExiledWithThis
                | Governed::LinkedPlayOnOwnTurn
                | Governed::PlayOpponentLibraryTop {
                    any_color: true,
                    ..
                }
                | Governed::ControlSearchAndExileFound
                | Governed::CastOnceFromGraveyardOf { .. }
        ),
        Capability::AnyTypeMana,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayFromExileOnceEachTurn { .. }),
        Capability::ReadsExilers,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayFromYourExile { .. }),
        Capability::ReadsWhoExiled,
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
        | Capabilities::when(terms.pay_life_mana_value, Capability::LifeForManaValue)
        | Capabilities::when(terms.pay_life_mana_value, Capability::AlternativeCostRule)
        | Capabilities::when(terms.pay_life_mana_value, Capability::CastsExiled)
}
