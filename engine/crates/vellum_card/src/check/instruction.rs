//! Checks that apply to one instruction and the operands it reads.

use super::costs::{may_pay_cost, ward_cost_ok};
use super::{Checked, Malformed, Scope, both};
use crate::ability::AbilityKind;
use crate::continuous::Duration;
use crate::effect::{Amount, DividedTotal, Effect, Found, Objects, Operands, Players, Recipients};
use crate::ids::Zone;
use crate::prompt::Shape;

/// Whether `effect` needs its ability's source object (`Resolution::needed_source` in
/// `vellum_rules`), so a dungeon room, an emblem's ability or a designation's ability cannot
/// use it ([`Malformed::NeedsSource`]).
const fn needs_source(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::DealDamage { .. }
            | Effect::DealDamageSplit {
                from: Objects::This,
                ..
            }
            | Effect::MarkAbilityUsed
            | Effect::FlipCoin(_)
            | Effect::ExileLinked(_)
            | Effect::Dig {
                take: crate::Taken::ExiledOneOfEachType,
                ..
            }
            | Effect::ExileUntilThisLeaves(_)
            | Effect::Mutate(_)
            | Effect::PutOntoBattlefield(
                crate::PutOnto {
                    attacking: Some(_),
                    ..
                } | crate::PutOnto { linked: true, .. }
            )
    )
}

/// Whether `matching` is of damage to "that player", or to them "or a permanent that player
/// controls", which is all the engine keeps of an [`Effect::ReplaceDamage`].
const fn about_that_player(matching: &crate::DamageMatch) -> bool {
    matches!(
        matching.to,
        Some(
            Recipients::Players(Players::ThatPlayer)
                | Recipients::Both(
                    Players::ThatPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: crate::Filter::Whose(&Players::ThatPlayer),
                    }
                )
        )
    )
}

/// Whether each of `choices` gives one keyword and there are two or more to choose among
/// ([`Malformed::KeywordChoice`]).
const fn one_keyword_each(choices: &[crate::Modification]) -> Result<(), Malformed> {
    if choices.len() < 2 {
        return Err(Malformed::KeywordChoice);
    }
    let mut i = 0;
    while i < choices.len() {
        let one = matches!(
            choices[i],
            crate::Modification::AddKeywords(set) if set.0.is_power_of_two()
        );
        if !one {
            return Err(Malformed::KeywordChoice);
        }
        i += 1;
    }
    Ok(())
}

/// Whether a results table covers each result of a `sides`-sided die once, its rows in
/// order ([`Malformed::DieTable`]). An empty table reads the result later, so it passes.
const fn die_table(sides: u8, results: &[crate::DieResult]) -> Result<(), Malformed> {
    if sides == 0 {
        return Err(Malformed::DieTable);
    }
    if results.is_empty() {
        return Ok(());
    }
    let mut next = 1;
    let mut i = 0;
    while i < results.len() {
        let row = results[i];
        if row.low != next || row.high < row.low || (row.high > sides && row.high != u8::MAX) {
            return Err(Malformed::DieTable);
        }
        // Nothing follows a row with no upper end.
        if row.high == u8::MAX && i + 1 < results.len() {
            return Err(Malformed::DieTable);
        }
        next = row.high.wrapping_add(1);
        i += 1;
    }
    if results[results.len() - 1].high >= sides {
        Ok(())
    } else {
        Err(Malformed::DieTable)
    }
}

/// Whether a [`crate::StackEffect::ChangeTargets`] of `of` changes what `ability` targets on
/// the stack, as [`Malformed::ChangeTargets`] says: `of` is a target spell or ability, and
/// "change the target" is said only of one with a single target, which has one target to
/// change (see CR 115.7a).
const fn change_targets_ok(
    ability: &crate::Ability,
    of: &Objects,
    how: &crate::TargetChange,
) -> bool {
    let Objects::Target(n) = of else {
        return false;
    };
    let targets = ability.targets();
    if n.index() >= targets.len() {
        return false;
    }
    let spec = targets[n.index()];
    let on_stack = spec.kind.spells() || spec.kind.abilities().is_some();
    on_stack
        && match how {
            crate::TargetChange::ChangeTheTarget => spec.single_target,
            crate::TargetChange::ChooseNew | crate::TargetChange::ChangeOneTo(_) => true,
        }
}

impl Scope<'_> {
    /// One instruction without those it holds: what the check asks of its entry alone, and
    /// of each of its operands.
    #[allow(clippy::too_many_lines)] // Each instruction is classified in one match.
    pub(super) const fn instruction(self, effect: &Effect) -> Checked {
        let source = if matches!(self.source, super::Source::None) && needs_source(effect) {
            Err(Malformed::NeedsSource)
        } else {
            Ok(())
        };
        if super::movement::misplaced_battlefield_or_hand(effect) {
            return Err(Malformed::Dig);
        }
        let entry = match effect {
            Effect::Search {
                filter,
                count,
                found: Found::RevealOneOfEachToHand,
                ..
            } if !matches!(
                (filter, count),
                (crate::Filter::AnyOf([_, _]), Amount::Fixed(2))
            ) =>
            {
                Err(Malformed::SearchRestriction)
            }
            Effect::SearchZones {
                found:
                    Found::RevealOneOfEachToHand
                    | Found::DifferentNamesOpponentSplit { .. }
                    | Found::DifferentNamesOntoBattlefieldTapped
                    | Found::OntoBattlefieldTappedWithoutShuffle,
                ..
            } => Err(Malformed::SearchRestriction),
            Effect::Keyword(keyword) => keyword.check(),
            Effect::CreateSizedTokens(sized) => sized_token(sized.token),
            Effect::OnStack(crate::StackEffect::Ward) => {
                if ward_cost_ok(self.ability) {
                    match self.ability.cost().parts() {
                        [crate::CostPart::LifeFor(amount)] => self.amount(amount),
                        _ => Ok(()),
                    }
                } else {
                    Err(Malformed::WardCost)
                }
            }
            Effect::OnStack(crate::StackEffect::ChangeTargets { of, how }) => {
                if change_targets_ok(self.ability, of, how) {
                    Ok(())
                } else {
                    Err(Malformed::ChangeTargets)
                }
            }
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
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::BecomeCopy {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::PermitCast {
                duration: Duration::WhileSource(_),
                ..
            } if matches!(
                self.ability.kind(),
                AbilityKind::Spell | AbilityKind::Static
            ) =>
            {
                Err(Malformed::WhileSource)
            }
            Effect::ChangeText {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::ChangeMana {
                duration: Duration::WhileSource(_),
                ..
            }
            | Effect::PermitCast {
                duration: Duration::EndOfCombat,
                ..
            } => Err(Malformed::WhileSource),
            Effect::ReplaceDamage {
                matching,
                rewrite,
                duration,
            } => {
                if !matches!(
                    duration,
                    Duration::EndOfTurn
                        | Duration::UntilYourNextTurn
                        | Duration::UntilYourNextEndStep
                        | Duration::EndOfYourNextTurn
                        | Duration::Indefinite
                ) {
                    Err(Malformed::WhileSource)
                } else if about_that_player(matching)
                    && matches!(
                        rewrite,
                        crate::Rewrite::Multiply(2..) | crate::Rewrite::Plus(1..)
                    )
                {
                    Ok(())
                } else {
                    Err(Malformed::NotYet(
                        "a lasting change of damage other than more damage to that player",
                    ))
                }
            }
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
            } => Err(Malformed::WhileControlled),
            // "For as long as [it] has a [kind] counter on it" follows the counters of the
            // permanent a layer change affects.
            Effect::ChangeRule {
                duration: Duration::WhileAffectedHas(_),
                ..
            }
            | Effect::ChangeMana {
                duration: Duration::WhileAffectedHas(_),
                ..
            }
            | Effect::ChangeText {
                duration: Duration::WhileAffectedHas(_),
                ..
            }
            | Effect::BecomeCopy {
                duration: Duration::WhileAffectedHas(_),
                ..
            }
            | Effect::PermitCast {
                duration: Duration::WhileAffectedHas(_),
                ..
            } => Err(Malformed::WhileAffectedHas),
            _ if super::movement::outlasts_no_exile(effect) => Err(Malformed::UntilAnotherExiled),
            Effect::ChangeRule { rule, .. } => self.rule(rule),
            Effect::DealDamage {
                to,
                amount: Amount::Divided { spec, total },
            } => {
                let allow_players = match to {
                    Recipients::Both(Players::Target(a), Objects::Target(b))
                        if a.index() == spec.index() && b.index() == spec.index() =>
                    {
                        true
                    }
                    Recipients::Permanents(Objects::Target(a)) if a.index() == spec.index() => {
                        false
                    }
                    Recipients::Players(_) | Recipients::Permanents(_) | Recipients::Both(..) => {
                        return Err(Malformed::Target);
                    }
                };
                self.divided_target(*spec, *total, allow_players)
            }
            Effect::AddCounters {
                objects,
                count: Amount::Divided { spec, total },
                ..
            } => {
                if !matches!(objects, Objects::Target(a) if a.index() == spec.index()) {
                    return Err(Malformed::Target);
                }
                self.divided_target(*spec, *total, false)
            }
            Effect::PreventDamage { to, side, .. }
                if !matches!(side, crate::PreventSide::To)
                    && !matches!(to, Recipients::Permanents(_)) =>
            {
                Err(Malformed::Target)
            }
            Effect::CounterInto { zone, .. } => match zone {
                Zone::Exile | Zone::Library => Ok(()),
                Zone::Hand
                | Zone::Battlefield
                | Zone::Graveyard
                | Zone::Stack
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Command => Err(Malformed::Countered),
            },
            Effect::CreateCopies {
                except: Some(ix), ..
            }
            | Effect::BecomeCopy {
                except: Some(ix), ..
            }
            | Effect::CopySpell {
                except: Some(ix), ..
            } if ix.index() >= self.face.excepts.len() => Err(Malformed::Copy),
            Effect::AddMana { .. } | Effect::AddProduct { .. }
                if !matches!(self.ability.kind(), AbilityKind::Mana) =>
            {
                Err(Malformed::AddMana)
            }
            Effect::RestartGame { .. } | Effect::Subgame
                if matches!(
                    self.ability.kind(),
                    AbilityKind::Replacement | AbilityKind::Mana
                ) =>
            {
                Err(Malformed::NewGame)
            }
            Effect::EndTurn if matches!(self.ability.kind(), AbilityKind::Replacement) => {
                Err(Malformed::EndTurn)
            }
            // Its cost is the ability's, paid for each age counter: mana alone or life alone.
            Effect::CumulativeUpkeep => {
                let cost = self.ability.cost();
                match cost.parts() {
                    [] => Ok(()),
                    [crate::CostPart::Life(n)] if *n > 0 && super::no_mana(cost) => Ok(()),
                    _ => Err(Malformed::Cost),
                }
            }
            Effect::Modify {
                objects,
                modifications,
                ..
            } => self.resolved_modifications(objects, modifications),
            // Two or more keywords, one each, for the controller to choose among.
            Effect::ModifyByChoice(by) => one_keyword_each(by.choices),
            // One object, picked: the one run of picks the interpreter asks. A hidden pick may
            // take up to `most`, one pick at a time.
            Effect::Choose { prompt, hidden, .. }
                if !(matches!(prompt.purpose.shape(), Shape::Pick)
                    && (prompt.most == 1 || (*hidden && prompt.most > 1))) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::Choose {
                hidden: true,
                optional,
                among,
                ..
            } if !*optional
                || !matches!(
                    among,
                    Objects::InZoneOf {
                        zone: Zone::Hand | Zone::Library,
                        ..
                    }
                ) =>
            {
                Err(Malformed::Chosen)
            }
            // Several objects, picked one at a time: the run of picks the interpreter asks.
            Effect::ChooseCards { prompt, .. }
                if !matches!(prompt.purpose.shape(), Shape::Pick) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::MayCast {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::CastPlayer),
            Effect::ExileUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::RevealUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::ExilePlayer),
            Effect::ExileUntil {
                matching: crate::ExileMatch::SharesTypeWithTriggeringSpell,
                ..
            } if !matches!(self.ability.trigger(), Some(trigger) if trigger.event.is_cast()) => {
                Err(Malformed::TriggeredOn)
            }
            Effect::MayCast {
                terms, free_below, ..
            } => super::costs::offered_terms(terms, free_below.is_some()),
            Effect::PermitCast {
                duration: Duration::UntilYourNextTurn,
                ..
            } => Err(Malformed::Permitted),
            Effect::PermitCast { terms, .. } => self.permitted(terms),
            // What a permanent enters changed to is settled as it arrives, so it reads nothing.
            Effect::PutOntoBattlefield(crate::PutOnto { changed, .. })
                if !super::movement::enters_changed(changed) =>
            {
                Err(Malformed::NotYet(
                    "PutOnto::changed with other than a subtype or losing all abilities",
                ))
            }
            // "An opponent's control" is `EachOpponent`, one of whom the controller chooses.
            Effect::PutOntoBattlefield(crate::PutOnto {
                under: Some(Players::EachPlayer | Players::EachOther(_)),
                ..
            })
            | Effect::ReturnTransformed {
                under: Some(Players::EachPlayer | Players::EachOpponent | Players::EachOther(_)),
                ..
            } => Err(Malformed::Under),
            Effect::Dig { .. } => super::movement::dig(effect),
            Effect::Fateseal {
                count: Amount::Fixed(1),
                ..
            } => Ok(()),
            Effect::Fateseal { .. } => Err(Malformed::Fateseal),
            Effect::Delay {
                ability, object, ..
            } => {
                let abilities = self.face.abilities;
                let delayed = ability.index() < abilities.len()
                    && match abilities[ability.index()].trigger() {
                        Some(trigger) => {
                            trigger.delayed
                                && !trigger.exact_turn
                                && (trigger.until.is_none()
                                    || (matches!(trigger.subject, crate::Subject::Carried(_))
                                        && object.is_some()
                                        && matches!(trigger.until, Some(Duration::EndOfTurn))))
                                && !matches!(trigger.event, crate::TriggerEvent::Reflexive)
                        }
                        None => false,
                    }
                    && !matches!(
                        object,
                        Some(
                            Objects::All { .. }
                                | Objects::InZoneOf { .. }
                                | Objects::CardsIn { .. }
                                | Objects::ExiledWithThis
                                | Objects::Pair
                                | Objects::And(..)
                                | Objects::LibraryTop { .. }
                                | Objects::Matching(..)
                                | Objects::ExceptThose(_)
                        )
                    );
                if delayed {
                    Ok(())
                } else {
                    Err(Malformed::Delayed)
                }
            }
            // A delayed ability with a duration is one of the face's own, written with
            // `Trigger::until`.
            Effect::GrantTrigger { ability } => {
                let abilities = self.face.abilities;
                let granted = ability.index() < abilities.len()
                    && matches!(
                        abilities[ability.index()].trigger(),
                        Some(t) if t.delayed
                            && t.until.is_some()
                            && !matches!(
                                t.until,
                                Some(
                                    Duration::WhileAttached
                                        | Duration::WhileSource(_)
                                        | Duration::EndOfCombat
                                        | Duration::EndOfYourNextTurn
                                        | Duration::UntilAnotherExiledWithThis
                                        | Duration::WhileAffectedHas(_)
                                )
                            )
                    );
                if granted {
                    Ok(())
                } else {
                    Err(Malformed::Delayed)
                }
            }
            // A reflexive ability is one of the face's own, written with `Trigger::REFLEXIVE`.
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                ..
            } => {
                let abilities = self.face.abilities;
                let reflexive = ability.index() < abilities.len()
                    && matches!(
                        abilities[ability.index()].trigger(),
                        Some(t) if t.delayed && matches!(t.event, crate::TriggerEvent::Reflexive)
                    );
                if !reflexive {
                    Err(Malformed::Delayed)
                } else if let Some(condition) = condition
                    && let Err(malformed) = self.condition(condition)
                {
                    Err(malformed)
                } else if let Some(carrying) = carrying {
                    self.amount(carrying)
                } else {
                    Ok(())
                }
            }
            Effect::AddManaInAnyCombination { colors, .. } if !colors.is_multicolored() => {
                Err(Malformed::ManaCombination)
            }
            Effect::ExtraTurn(_, Some(ability)) => {
                let abilities = self.face.abilities;
                if ability.index() < abilities.len()
                    && matches!(abilities[ability.index()].trigger(), Some(t) if t.delayed && t.exact_turn && matches!(t.event, crate::TriggerEvent::Step(_)))
                {
                    Ok(())
                } else {
                    Err(Malformed::Delayed)
                }
            }
            Effect::GetEmblem { emblem, .. } => super::check_emblem(emblem),
            Effect::RollDie(crate::Roll { sides, results, .. }) => die_table(*sides, results),
            Effect::MayPay { cost, .. } => may_pay_cost(cost),
            Effect::ChangeMana {
                change:
                    crate::ManaChange::Adds {
                        added: crate::Added::AnyColor(0),
                        ..
                    },
                ..
            } => Err(Malformed::ManaChange),
            Effect::ChangeMana { change, .. } if !change.adds_what_it_asks() => {
                Err(Malformed::ManaChange)
            }
            Effect::Sequence(_)
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForEachObject { .. }
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::SacrificeChosen { .. }
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Counter(_)
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::ReturnTransformed { .. }
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::Flip(_)
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ExileUntil { .. }
            | Effect::Wish { .. }
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Draw { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::DealDamage { .. }
            | Effect::PreventDamage { .. }
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::AddCounters { .. }
            | Effect::Earthbend { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::DistributeCounters { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::RemoveCounters { .. }
            | Effect::RemoveAllCounters(_)
            | Effect::DoubleCounters { .. }
            | Effect::MoveCounter { .. }
            | Effect::PutCountersOf { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::AddMana { .. }
            | Effect::AddManaOfKind { .. }
            | Effect::AddManaUntilEndOfCombat { .. }
            | Effect::AddManaInAnyCombination { .. }
            | Effect::AddManaOfOneColor { .. }
            | Effect::AddProduct { .. }
            | Effect::ChangeText { .. }
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeControl(..)
            | Effect::DealDamageSplit { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::Attach { .. }
            | Effect::ChangeMana { .. }
            | Effect::GainFlashback(_)
            | Effect::UntapUpTo { .. }
            | Effect::WinGame(_)
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::LoseGame(_)
            | Effect::ControlPlayer(..)
            | Effect::RestartGame { .. }
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalPhases { .. }
            | Effect::ExtraTurn(_, None) => Ok(()),
        };
        let operands = if matches!(
            effect,
            Effect::DealDamage {
                amount: Amount::Divided { .. },
                ..
            } | Effect::AddCounters {
                count: Amount::Divided { .. },
                ..
            }
        ) {
            Ok(())
        } else if let Effect::SacrificeChosen {
            player,
            filter,
            count,
            ..
        } = effect
        {
            // The count is each of the players' own, who is "that player" in it.
            let each = Scope {
                for_a_player: true,
                ..self
            };
            both(
                both(self.players(player), self.filter(filter)),
                each.amount(count),
            )
        } else {
            self.operands(effect.operands())
        };
        both(source, both(entry, operands))
    }

    const fn divided_target(
        self,
        spec: crate::SpecIx,
        total: DividedTotal,
        allow_players: bool,
    ) -> Checked {
        let targets = self.ability.targets();
        if spec.index() >= targets.len() {
            return Err(Malformed::Target);
        }
        let target = targets[spec.index()];
        let total_ok = match total {
            DividedTotal::Fixed(n) => n > 0 && !target.up_to_x && target.count == n,
            DividedTotal::X => target.up_to_x,
        };
        let kind_ok = if allow_players {
            matches!(
                target.kind,
                crate::TargetKind::Permanent
                    | crate::TargetKind::Player
                    | crate::TargetKind::PermanentOrPlayer
            )
        } else {
            matches!(target.kind, crate::TargetKind::Permanent)
        };
        if target.required() <= 1 && total_ok && kind_ok {
            Ok(())
        } else {
            Err(Malformed::Target)
        }
    }

    const fn operands(self, operands: Operands) -> Checked {
        let players = match operands.players {
            Some(players) => self.players(players),
            None => Ok(()),
        };
        let others = match operands.others {
            Some(players) => self.players(players),
            None => Ok(()),
        };
        let objects = match operands.objects {
            Some(objects) => self.objects(objects),
            None => Ok(()),
        };
        let to = match operands.to {
            Some(objects) => self.objects(objects),
            None => Ok(()),
        };
        let amount = match operands.amount {
            Some(amount) => self.amount(amount),
            None => Ok(()),
        };
        let size = match operands.size {
            Some(amount) => self.amount(amount),
            None => Ok(()),
        };
        let filter = match operands.filter {
            Some(filter) => self.filter(filter),
            None => Ok(()),
        };
        let condition = match operands.condition {
            Some(condition) => self.condition(condition),
            None => Ok(()),
        };
        let mut parts = Ok(());
        let mut i = 0;
        while i < operands.parts.len() {
            let (to, amount) = &operands.parts[i];
            parts = both(
                parts,
                both(self.operands(to.operands()), self.amount(amount)),
            );
            i += 1;
        }
        both(
            both(both(players, others), parts),
            both(
                both(objects, to),
                both(both(both(amount, size), filter), condition),
            ),
        )
    }
}

/// Whether [`Effect::CreateSizedTokens`] can make `token`: one face [`crate::Ability::sized_by_x`].
const fn sized_token(token: &crate::CardDef) -> Checked {
    let [face] = token.faces else {
        return Err(Malformed::SizedToken);
    };
    let mut i = 0;
    while i < face.abilities.len() {
        if face.abilities[i].is_sized_by_x() {
            return Ok(());
        }
        i += 1;
    }
    Err(Malformed::SizedToken)
}
