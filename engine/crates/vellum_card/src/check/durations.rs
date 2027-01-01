//! Which instructions take which durations: those bound to the source of the ability
//! ([`Duration::WhileSource`]) or to one object's controller or attachment, and those that follow
//! a permanent other than the source: the counters on what an effect is on
//! ([`Duration::WhileAffectedHas`]), whether it stays tapped ([`Duration::WhileAffectedTapped`])
//! and the Aura or Equipment attached to it, one in particular ([`Duration::WhileAttachedToIt`]) or
//! any ([`Duration::WhileAffectedMatches`]). One follows the
//! ability's own card in exile ([`Duration::UntilThisCardCastFromExile`]).

use crate::DamageInstruction;
use crate::ability::AbilityKind;
use crate::continuous::{Duration, Governed, Modification, PlayerRules, When};
use crate::effect::{Effect, Objects, Players, Recipients};
use crate::filter::Filter;

use super::{Checked, Malformed, Scope};

/// Whether `owner_of` and `cards` name the same set of permitted cards in `const` context.
const fn same_permitted_objects(a: &Objects, b: &Objects) -> bool {
    match (a, b) {
        (Objects::Those, Objects::Those)
        | (Objects::Milled, Objects::Milled)
        | (Objects::ExiledThisWay, Objects::ExiledThisWay)
        | (Objects::Each, Objects::Each)
        | (Objects::Carried, Objects::Carried)
        | (Objects::TriggeredOn, Objects::TriggeredOn) => true,
        (Objects::Target(x), Objects::Target(y)) => x.index() == y.index(),
        _ => false,
    }
}

/// How long the effect `effect` starts lasts, if it says so and one of these durations could be
/// asked of it.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other instruction starts an effect that one of these durations could be on"
)]
const fn lasting(effect: &Effect) -> Option<Duration> {
    match effect {
        Effect::Modify { duration, .. }
        | Effect::ModifyByChoice(crate::effect::ByChoice { duration, .. })
        | Effect::ChangeText { duration, .. }
        | Effect::ExchangeRulesText(_, _, duration)
        | Effect::ChangeRule { duration, .. }
        | Effect::ChangeMana { duration, .. }
        | Effect::BecomeCopy { duration, .. }
        | Effect::Choice(crate::ChoiceEffect::MayCopyCardThatLeft { duration, .. })
        | Effect::PermitCast { duration, .. }
        | Effect::PermitCastFreeFor { duration, .. }
        | Effect::ReplaceDamage { duration, .. }
        | Effect::ReplaceUntil { duration, .. } => Some(*duration),
        Effect::ReplaceNextDraw { lasting, .. } => *lasting,
        _ => None,
    }
}

impl Scope<'_> {
    /// Whether an instruction takes a duration bound to the ability's source, to the controller
    /// or the attachment of what it affects, or to the combat phase, if it has one.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "every other instruction and duration is taken"
    )]
    pub(super) const fn bound(self, effect: &Effect) -> Checked {
        match effect {
            // "The last chosen direction" is read of a permanent for as long as it is there, which an
            // effect that outlasts it can't do.
            Effect::ChangeRule {
                rule:
                    crate::RuleChange {
                        what: Governed::AttackNearest(crate::SeatDirection::Chosen),
                        ..
                    },
                ..
            } => Err(Malformed::NotYet(
                "Governed::AttackNearest(SeatDirection::Chosen) outside a static ability",
            )),
            // "For as long as [this permanent] ...": the duration follows the source of the
            // resolving ability, so a spell, which has no permanent as its source, cannot say
            // it, and nor can a static ability, whose effect lasts as long as the ability does
            // (see CR 611.3a). Only a layer change, a rule change and a
            // permission to cast start bound to a source.
            Effect::Modify {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::ModifyByChoice(crate::effect::ByChoice {
                duration: Duration::WhileSource(_),
                ..
            })
            | Effect::ChangeRule {
                duration: Duration::WhileSource(_) | Duration::WhileSameController,
                ..
            }
            | Effect::BecomeCopy {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::Choice(crate::ChoiceEffect::MayCopyCardThatLeft {
                duration: Duration::WhileSource(_),
                ..
            })
            | Effect::PermitCast {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::PermitCastFreeFor {
                duration: Duration::WhileSource(_),
                ..
            } if matches!(
                self.ability.kind(),
                AbilityKind::Spell | AbilityKind::Static
            ) =>
            {
                Err(Malformed::WhileSource)
            }
            // A shield that lasts while the source remains needs a permanent as its source too.
            // Only a shield on a target or on the source itself keeps that duration: one on a
            // player or a group would end with the turn.
            Effect::Damage(DamageInstruction::PreventDamage {
                to,
                prevention: crate::effect::Prevention::AllWhileSourceRemains,
                ..
            }) if matches!(
                self.ability.kind(),
                AbilityKind::Spell | AbilityKind::Static
            ) || !matches!(
                to,
                Recipients::Permanents(Objects::Target(_) | Objects::This)
            ) =>
            {
                Err(Malformed::WhileSource)
            }
            // "For as long as they control it" is of a rule change alone.
            Effect::Modify {
                duration: Duration::WhileSameController,
                ..
            }
            | Effect::ChangeText {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::ChangeMana {
                duration: Duration::WhileSource(_) | Duration::WhileSameController,
                ..
            }
            | Effect::PermitCast {
                duration: Duration::EndOfCombat | Duration::WhileSameController,
                ..
            }
            | Effect::PermitCastFreeFor {
                duration: Duration::EndOfCombat | Duration::WhileSameController,
                ..
            } => Err(Malformed::WhileSource),
            // "Until you lose control of" or "until it becomes unattached" one object: a rule of
            // the game or a mana change has no object whose controller or attachment it follows.
            Effect::ChangeRule {
                duration: Duration::WhileControlled | Duration::WhileAttached,
                ..
            }
            | Effect::ChangeMana {
                duration: Duration::WhileControlled | Duration::WhileAttached,
                ..
            }
            | Effect::PermitCast {
                duration: Duration::WhileControlled | Duration::WhileAttached,
                ..
            }
            | Effect::PermitCastFreeFor {
                duration: Duration::WhileControlled | Duration::WhileAttached,
                ..
            } => Err(Malformed::WhileControlled),
            _ => Ok(()),
        }
    }

    /// Whether the duration of `effect` follows something its instruction can follow.
    /// [`Duration::WhileAffectedHas`] is only for [`Effect::Modify`], whose permanent has the
    /// counters, and for a rule that goads those permanents or limits whom they attack or block
    /// ([`Effect::ChangeRule`]). [`Duration::WhileAffectedTapped`] is only for a change of a rule about
    /// permanents ([`Effect::ChangeRule`]). [`Duration::WhileAffectedMatches`] is only for
    /// [`Effect::Modify`], and only of what is attached to the permanent, whoever reads it: the
    /// rules ask again as attachments move and leave. [`Duration::WhileAttachedToIt`] is only for a change of control and a copy
    /// effect, each kept by one attachment: the source, or what became attached.
    /// [`Duration::UntilThisCardCastFromExile`] is only for an [`Effect::Modify`] that changes no
    /// controller. [`Duration::EndOfTheirNextTurn`] is only for a permission to one player
    /// (and for the trigger of an ability about one, which `super::trigger::granted` checks),
    /// [`Duration::UntilTheirNextTurn`] for a change of a rule, of one player,
    /// [`Duration::WhileMonarch`] for an [`Effect::Modify`], of one player,
    /// [`Duration::DuringTheirNextTurn`] for "can't cast [spells]", "skips [phases]" and "attacks if
    /// able", and
    /// [`Duration::ControllersNextCombat`] for "attacks if able". A replacement of each draw of a
    /// player ([`Effect::ReplaceNextDraw`]) lasts for a time that turns alone end.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "no other instruction permits a player to cast"
    )]
    pub(super) const fn followed(self, effect: &Effect) -> Checked {
        match lasting(effect) {
            // Only the copy replacements take it: the rules end only a copy effect.
            Some(Duration::UntilTurnedFaceDown) => Err(Malformed::Copy),
            // It lasts while what a delayed ability carries is exiled or while a player has a counter.
            Some(
                Duration::WhileAnyCarriedExiled
                | Duration::WhileFirstCarriedRemains
                | Duration::WhilePlayerHas(_),
            ) => Err(Malformed::Delayed),
            Some(Duration::WhileAffectedHas(_))
                if !matches!(
                    effect,
                    Effect::Modify { .. }
                        | Effect::ChangeRule {
                            rule: crate::RuleChange {
                                what: Governed::AttackYouOrYourPlaneswalkers(_)
                                    | Governed::AttackYouOrYourPermanents(_)
                                    | Governed::BlocksOnly { .. }
                                    | Governed::GoadedMatching(_),
                                ..
                            },
                            ..
                        }
                ) =>
            {
                Err(Malformed::WhileAffectedHas)
            }
            Some(Duration::WhileSourceTappedAnd(filter)) => {
                let by_power = matches!(
                    filter,
                    Filter::Stat {
                        stat: crate::Stat::Power,
                        value: crate::StatValue::SourcePower,
                        ..
                    }
                );
                match effect {
                    Effect::Modify {
                        objects: objects @ Objects::Target(_),
                        ..
                    } if by_power => self.objects(objects),
                    _ => Err(Malformed::NotYet(
                        "`Duration::WhileSourceTappedAnd` but on an `Effect::Modify` of a target, comparing its power with `StatValue::SourcePower`",
                    )),
                }
            }
            Some(Duration::UntilEndOfYourNextUpkeep)
                if !matches!(effect, Effect::Modify { .. }) =>
            {
                Err(Malformed::NotYet(
                    "`Duration::UntilEndOfYourNextUpkeep` on another instruction than an `Effect::Modify`",
                ))
            }
            Some(Duration::WhileAffectedMatches(filter)) => {
                let attached =
                    matches!(filter, Filter::Enchanted { ours: false } | Filter::Equipped);
                if attached && matches!(effect, Effect::Modify { .. }) {
                    Ok(())
                } else {
                    Err(Malformed::WhileAffectedMatches)
                }
            }
            Some(
                Duration::EndOfTurn
                | Duration::EndOfYourNextTurn
                | Duration::UntilYourNextTurn
                | Duration::Indefinite,
            ) if matches!(effect, Effect::ReplaceNextDraw { .. }) => Ok(()),
            Some(_) if matches!(effect, Effect::ReplaceNextDraw { .. }) => {
                Err(Malformed::LastingDraws)
            }
            Some(Duration::WhileAffectedTapped) if !matches!(effect, Effect::ChangeRule { rule, .. } if rule.what.about().is_some()) => {
                Err(Malformed::WhileAffectedTapped)
            }
            Some(Duration::UntilThisCardCastFromExile) => match effect {
                Effect::Modify { modifications, .. } if !changes_control(modifications) => Ok(()),
                _ => Err(Malformed::UntilCastFromExile),
            },
            Some(Duration::ControllersNextCombat) => next_combat(effect),
            Some(Duration::ThatCombat) => that_combat(effect),
            // Its waiting part is only read of a ban on casting, a skipped step or phase, a ban
            // on attacking you that a resolved effect makes for a named player, a ban on attacking
            // for all but the creatures an effect names, a requirement on creatures it names, and
            // one on the creatures a targeted player controls.
            Some(Duration::DuringTheirNextTurn) if !matches!(effect, Effect::ChangeRule { rule, .. } if (matches!(rule.what, Governed::CastSpells(_)) || rule.what.takes_part_of_turn()) && matches!(rule.when, When::Never) || matches!(rule.what, Governed::PlayersCreaturesAttackPermanentIfAble(_) | Governed::PlayersCreaturesAttackYouIfAble) || matches!((rule.what, rule.players), (Governed::MustAttack(Objects::All { zone: crate::Zone::Battlefield, .. }), Players::Target(_))) || matches!((rule.what, rule.players, rule.when), (Governed::AttackYou(Objects::All { zone: crate::Zone::Battlefield, .. }) | Governed::AttackYouOrYourPlaneswalkers(Objects::All { zone: crate::Zone::Battlefield, .. }) | Governed::AttackYouOrYourPermanents(Objects::All { zone: crate::Zone::Battlefield, .. }), Players::ThatPlayer, When::Never)) || matches!((rule.players, rule.when), (Players::Target(_), When::Never)) && rule.what.spares_those() || rule.what.awaits_controllers_turn() && (!matches!(rule.what, Governed::Attack(_)) || matches!(rule.when, When::Never))) => {
                Err(Malformed::DuringTheirNextTurn)
            }
            Some(Duration::EndOfTheirNextTurn | Duration::UntilTheirNextEndStep) => match effect {
                Effect::PermitCast {
                    player: Players::OwnerOf(owned),
                    cards,
                    ..
                }
                | Effect::PermitCastFreeFor {
                    player: Players::OwnerOf(owned),
                    cards,
                    ..
                } if same_permitted_objects(owned, cards) => Ok(()),
                Effect::PermitCast {
                    player:
                        Players::OwnerOf(_)
                        | Players::EachPlayer
                        | Players::EachOpponent
                        | Players::EachOther(_),
                    ..
                }
                | Effect::PermitCastFreeFor {
                    player:
                        Players::OwnerOf(_)
                        | Players::EachPlayer
                        | Players::EachOpponent
                        | Players::EachOther(_),
                    ..
                } => Err(Malformed::TheirNextTurn),
                Effect::PermitCast { .. } | Effect::PermitCastFreeFor { .. } => Ok(()),
                _ => Err(Malformed::TheirNextTurn),
            },
            Some(Duration::ThroughNextCombat(players)) => match effect {
                Effect::PermitCast { .. } | Effect::PermitCastFreeFor { .. } => {
                    self.players(players)
                }
                _ => Err(Malformed::NotYet(
                    "`Duration::ThroughNextCombat` but on a permission to cast or play cards",
                )),
            },
            Some(Duration::UntilTheirNextTurn(players)) => match (effect, players) {
                // Each player's requirement to attack one permanent starts by itself, for a
                // duration of its own.
                (Effect::ChangeRule { rule, .. }, Players::Target(_) | Players::ThatPlayer)
                    if !matches!(
                        rule.what,
                        Governed::PlayersCreaturesAttackPermanentIfAble(_)
                    ) =>
                {
                    self.players(players)
                }
                _ => Err(Malformed::UntilTheirNextTurn),
            },
            Some(Duration::WhileMonarch(players)) => match (effect, players) {
                (Effect::Modify { .. }, Players::Target(_) | Players::ThatPlayer) => {
                    self.players(players)
                }
                _ => Err(Malformed::WhileMonarch),
            },
            // The turns are counted by the kernel for a rule change alone.
            Some(Duration::EndOfNextTurn) if !matches!(effect, Effect::ChangeRule { .. }) => {
                Err(Malformed::NotYet(
                    "`Duration::EndOfNextTurn` on another instruction than a rule change",
                ))
            }
            Some(Duration::UntilTheirNextUntapStep(players)) => match (effect, players) {
                (Effect::Modify { .. }, Players::ControllerOf(Objects::Target(_))) => {
                    self.players(players)
                }
                _ => Err(Malformed::NotYet(
                    "`Duration::UntilTheirNextUntapStep` but on an `Effect::Modify`, for the controller of a target",
                )),
            },
            Some(Duration::UntilPlayerCasts(filter)) => match (effect, filter) {
                (Effect::Modify { modifications, .. }, Filter::Types(_))
                    if !changes_control(modifications) =>
                {
                    Ok(())
                }
                _ => Err(Malformed::NotYet(
                    "`Duration::UntilPlayerCasts` but on an `Effect::Modify` that changes no controller, until a spell of some `Filter::Types` is cast",
                )),
            },
            Some(Duration::EndOfTurnOrRolled(_)) => match effect {
                Effect::Modify { modifications, .. } if !changes_control(modifications) => Ok(()),
                _ => Err(Malformed::NotYet(
                    "`Duration::EndOfTurnOrRolled` but on an `Effect::Modify` that changes no controller",
                )),
            },
            Some(Duration::WhileTopOfLibrary) => while_top_of_library(effect),
            Some(Duration::WhileTapped(objects)) => {
                if matches!(effect, Effect::BecomeCopy { .. })
                    && matches!(objects, Objects::Target(_))
                {
                    self.objects(objects)
                } else {
                    Err(Malformed::WhileTapped)
                }
            }
            Some(Duration::WhileAttachedToIt(objects)) => {
                let kept = if let Effect::Modify { modifications, .. } = effect {
                    only_control(modifications)
                } else {
                    matches!(effect, Effect::BecomeCopy { .. })
                };
                if kept && matches!(objects, Objects::This | Objects::Carried) {
                    self.objects(objects)
                } else {
                    Err(Malformed::WhileAttachedToIt)
                }
            }
            _ => Ok(()),
        }
    }

    /// "At the beginning of that turn's end step": what an extra turn names is one of the face's
    /// own abilities, which waits for a step of exactly that turn.
    pub(super) const fn in_extra_turn(self, ability: crate::AbilityIx) -> Checked {
        let abilities = self.face.abilities;
        if ability.index() < abilities.len()
            && matches!(abilities[ability.index()].trigger(), Some(t) if t.delayed && t.exact_turn && !matches!(t.whose, Players::ThatPlayer) && matches!(t.event, crate::TriggerEvent::Step(_)))
        {
            Ok(())
        } else {
            Err(Malformed::Delayed)
        }
    }

    /// An extra turn during which a rule is changed ([`crate::KeywordEffect::ExtraTurn`]).
    pub(super) const fn turn_with_rule(self, extra: &crate::effect::ExtraTurn) -> Checked {
        if !extra.is_sayable() {
            return Err(Malformed::Rules);
        }
        if let Some(ability) = extra.delayed
            && let Err(malformed) = self.in_extra_turn(ability)
        {
            return Err(malformed);
        }
        self.rule(extra.rule)
    }
}

/// Whether `effect` may last for its permanents' controller's next combat phase: its waiting part is
/// only read of a requirement on creatures the effect names.
const fn next_combat(effect: &Effect) -> Checked {
    if let Effect::ChangeRule { rule, .. } = effect
        && let Governed::MustAttack(Objects::Target(_) | Objects::Those) = rule.what
    {
        Ok(())
    } else {
        Err(Malformed::ControllersNextCombat)
    }
}

/// Whether `effect` may last for "that combat": its waiting part is only read of whether those
/// creatures attack, and whom.
const fn that_combat(effect: &Effect) -> Checked {
    if let Effect::ChangeRule { rule, .. } = effect
        && let Governed::MustAttack(Objects::Those)
        | Governed::AttackYouOrYourPlaneswalkers(Objects::Those)
        | Governed::AttackYouOrYourPermanents(Objects::Those) = rule.what
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Duration::ThatCombat` on another instruction than a rule change of whether those creatures attack",
        ))
    }
}

/// Whether one of `modifications` gives a player control, or multiplies each permanent's own power,
/// which start an effect of each permanent's own.
const fn changes_control(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if matches!(
            modifications[i],
            Modification::Control | Modification::ControlBy(_) | Modification::MultiplyPt { .. }
        ) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `effect` is one that follows the top card of a library
/// ([`Duration::WhileTopOfLibrary`]): its controller plays with that card revealed, or may play it.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other instruction says something of the top card of a library"
)]
const fn while_top_of_library(effect: &Effect) -> Checked {
    match effect {
        Effect::ChangeRule { rule, .. }
            if matches!(rule.what, Governed::Player(said) if said.bits() == PlayerRules::TOP_CARD_REVEALED.bits())
                && matches!((rule.players, rule.when), (Players::You, When::AsUsual)) =>
        {
            Ok(())
        }
        Effect::PermitCast {
            player: Players::You,
            cards: Objects::Those,
            ..
        } => Ok(()),
        _ => Err(Malformed::NotYet(
            "`Duration::WhileTopOfLibrary` but on `PlayerRules::TOP_CARD_REVEALED` for you, or on a `permit_cast` of `those()` to you",
        )),
    }
}

/// Whether each of `modifications` gives a player control.
const fn only_control(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(
            modifications[i],
            Modification::Control | Modification::ControlBy(_)
        ) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `replacement` may last for a while as "if one or more tokens would be created under
/// your control, twice that many of those tokens are created instead" does. It may only multiply:
/// a game asks the order of replacements (see CR 616.1) only when a static ability among its cards
/// can need it. Multipliers alone never do, and what adds tokens is such a static ability.
pub(super) const fn more_tokens(replacement: &crate::Replacement) -> bool {
    matches!(
        *replacement,
        crate::Replacement {
            replaces: crate::Replaced::Tokens {
                players: crate::Players::You,
                first_each_turn: false,
                of: None,
            },
            rewrite: crate::Rewrite::Multiply(2..),
        }
    )
}
