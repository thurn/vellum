//! Taking control of a spell: "gain control of that spell and you may choose new targets for
//! it", and the "choose target spell, then flip a coin" that comes before it where the flip
//! decides what happens to the spell.

use super::super::Ctx;
use super::super::filters::{Kind, Noun};
use super::super::words::{counted, mana_text, types as types_named, with_article};
use crate::continuous::Modification;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::{StackEffect, TargetChange};

/// How any one spell or ability is targeted, and how a counter of it lists them.
pub(super) const ANY_ONE: &str = "target spell or ability";
pub(super) const ANY_ONE_LISTED: &str = "target spell, activated ability, or triggered ability";

impl Ctx {
    /// "Counter target spell, activated ability, or triggered ability": a counter of any one
    /// spell or ability lists them, where a change of targets says "spell or ability".
    pub(super) fn counters_target(&mut self, spells: Objects) -> String {
        let said = self.acts(("counter", "counters"), spells, "");
        let any_one = matches!(spells, Objects::Target(target) if self
            .targets
            .get(target.index())
            .is_some_and(|&spec| spec == crate::TargetSpec::spell_or_ability()));
        if any_one {
            said.replace(ANY_ONE, ANY_ONE_LISTED)
        } else {
            said
        }
    }

    /// The clauses of an instruction about a spell or ability on the stack.
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per instruction.
    pub(super) fn on_stack(&mut self, instruction: StackEffect) -> Vec<String> {
        vec![match instruction {
            // The keyword line says the whole ability; this is its reminder's effect.
            StackEffect::Ward => {
                "counter that spell or ability unless that player pays the ward cost".to_owned()
            }
            // Three sentences, the last two of them about the copy.
            StackEffect::CounterThenMayCopy { spell, condition } => {
                let counter = self.acts(("counter", "counters"), spell, "");
                let condition = self.condition(*condition);
                return vec![
                    counter,
                    format!("if {condition}, you may copy the spell countered this way"),
                    "you may choose new targets for the copy".to_owned(),
                ];
            }
            StackEffect::CounterToLibraryEnd(spell) => {
                return vec![
                    self.acts(("counter", "counters"), spell, ""),
                    "if that spell is countered this way, put that card on your choice of the top \
                     or bottom of its owner's library instead of into that player's graveyard"
                        .to_owned(),
                ];
            }
            StackEffect::CounterToLibraryBottom(spell) => {
                return vec![
                    self.acts(("counter", "counters"), spell, ""),
                    "if that spell is countered this way, put it on the bottom of its owner's \
                     library instead of into that player's graveyard"
                        .to_owned(),
                ];
            }
            StackEffect::ExileRemembered { spell, kind, count } => {
                let counters = if let Amount::Fixed(n) = *count {
                    let kind = kind.name();
                    counted(n, &format!("{kind} counter"), &format!("{kind} counters"))
                } else {
                    self.quantity(*count, &format!("{} counters", kind.name()))
                };
                format!(
                    "{}'s controller exiles it with {counters} on it",
                    self.taken_spell(spell)
                )
            }
            StackEffect::PutRemembered { card, player } => {
                // The player is the one whose upkeep the sentence before it named.
                let player = if player == Players::ThatPlayer {
                    "the player".to_owned()
                } else {
                    self.player(player)
                };
                format!(
                    "{player} puts {} onto the stack as a copy of the original spell",
                    self.objects(card)
                )
            }
            StackEffect::CounterOntoBattlefield(spell, types) => {
                return vec![
                    self.acts(("counter", "counters"), spell, ""),
                    format!(
                        "if {} spell is countered this way, put that card onto the battlefield \
                         under your control instead of into its owner's graveyard",
                        with_article(&types_named(types).join(" or "))
                    ),
                ];
            }
            StackEffect::CopyForPaidTargets(cost) => {
                return vec![
                    format!(
                        "you may choose any number of other creatures that spell could target and \
                         pay {} for each of those creatures",
                        mana_text(cost)
                    ),
                    "if you do, for each of those creatures, copy that spell".to_owned(),
                    "the copy targets that creature".to_owned(),
                ];
            }
            StackEffect::CopyForOtherOpponents => {
                "for each other opponent, choose that player or a permanent they control, copy \
                 that spell, and the copy targets the chosen player or permanent"
                    .to_owned()
            }
            StackEffect::ChangeTargets { of, how } => self.change_targets(of, how),
            StackEffect::RetargetAnyOthers => {
                "you may choose new targets for any number of other spells and/or abilities"
                    .to_owned()
            }
            StackEffect::RetargetByGreatestReveal { silent, .. } => {
                return vec![
                    "each player reveals the top card of their library".to_owned(),
                    "the player who reveals the card with the greatest mana value may change the \
                     target or targets"
                        .to_owned(),
                    "if two or more cards are tied for greatest, the target or targets remain \
                     unchanged"
                        .to_owned(),
                    format!(
                        "changing targets this way doesn't trigger abilities of {}",
                        self.noun(*silent, Kind::Permanent).plural(Kind::Permanent)
                    ),
                ];
            }
            StackEffect::CounterOpponentsUnlessPaid(mana) => format!(
                "for each spell and ability your opponents control, counter it unless its \
                 controller pays {}",
                mana_text(mana)
            ),
            StackEffect::GainControl { of } => format!("gain control of {}", self.taken_spell(of)),
            StackEffect::CopyTargeting { of, to } => self.copy_targeting(of, to),
            StackEffect::CopyForEachLegal { of, among } => self.copy_for_each_legal(of, *among),
            StackEffect::CopyForEachPermanentOrPlayer(of) => {
                return self.copy_for_each_other(of);
            }
            StackEffect::CopyControlledExceptSelf => {
                return vec![
                    "copy all spells you control, then copy all other activated and triggered \
                     abilities you control"
                        .to_owned(),
                    "you may choose new targets for the copies".to_owned(),
                ];
            }
            StackEffect::ExileOtherSpellsAndCounterAbilities => {
                "exile all other spells and counter all abilities".to_owned()
            }
            StackEffect::CounterOpposingEntries => {
                self.done_this_way = Some("countered");
                "counter all spells your opponents control and all abilities your opponents control"
                    .to_owned()
            }
            StackEffect::CounterAbilities(players) => {
                self.done_this_way = Some("countered");
                let who = if players == Players::EachOpponent {
                    "your opponents control".to_owned()
                } else {
                    self.controls(players, true)
                };
                format!("counter all abilities {who}")
            }
            StackEffect::ExileOnResolveWith(_, kind) => format!(
                "exile that card with {} counter on it instead of putting it into your graveyard \
                 as it resolves",
                super::super::words::with_article(kind.name())
            ),
            StackEffect::SuspendAsResolves(_, time) => format!(
                "exile that card with {} on it instead of putting it into your graveyard as it \
                 resolves. Then if the exiled card doesn't have suspend, it gains suspend",
                super::super::words::counted(time, "time counter", "time counters")
            ),
            StackEffect::MayExileLinkedAsResolves(spells) => format!(
                "you may exile {} instead of putting it into its owner's graveyard as it resolves",
                self.objects(spells)
            ),
            StackEffect::GainsRebound(spells) => format!("{} gains rebound", self.objects(spells)),
            // "Whenever you cast ... with a mana cost that contains {X}, double the value of X."
            StackEffect::DoubleX(_) => "double the value of X".to_owned(),
            StackEffect::SetX { value, .. } => format!("the value of X become {value}"),
            StackEffect::PlotAsResolves(spells) => format!(
                "exile {} instead of putting it into your graveyard as it resolves. If you do, it \
                 becomes plotted",
                self.objects(spells)
            ),
            StackEffect::ExileAndReturnAtEndStep(_) => "exile that card instead of putting it \
                 into your graveyard as it resolves. If you do, return it to your hand at the \
                 beginning of the next end step"
                .to_owned(),
        }]
    }

    /// The spell a player gains control of: "target spell" the first time and "that spell"
    /// after.
    pub(super) fn taken_spell(&mut self, of: Objects) -> String {
        if let Objects::Target(n) = of {
            self.target(n).unwrap_or_else(|| "that spell".to_owned())
        } else {
            self.objects(of)
        }
    }

    /// "Copy that spell. The copy targets ~": Ivy, Gleeful Spellthief's. For every permanent it
    /// could target, "copy that spell for each other creature you control that the spell could
    /// target. Each copy targets a different one of those creatures": Zada, Hedron Grinder's.
    pub(super) fn copy_targeting(&mut self, of: Objects, to: Objects) -> String {
        let spell = self.taken_spell(of);
        if let Objects::Other(&Objects::All { filter, .. }) | Objects::All { filter, .. } = to {
            let creatures = matches!(
                filter,
                Filter::All(parts) if parts.contains(&Filter::Types(crate::Types::CREATURE))
            );
            let those = if creatures { "creatures" } else { "permanents" };
            // The spell was named just before, so it is "the spell" here.
            let each = (self.objects(to))
                .replace("that spell could target", "that the spell could target");
            return format!(
                "copy {spell} for {each}. Each copy targets a different one of those {those}"
            );
        }
        format!("copy {spell}. The copy targets {}", self.objects(to))
    }

    /// "That player copies that spell for each other creature they control that the spell could
    /// target. Each copy targets a different one of those creatures": Mirrorwing Dragon's.
    fn copy_for_each_legal(&mut self, of: Objects, among: Objects) -> String {
        let Objects::Other(&Objects::InZoneOf {
            players: Players::ThatPlayer,
            filter: Filter::All(parts),
            ..
        }) = among
        else {
            return self.copy_for_each_of_all(of, among);
        };
        let spell = self.taken_spell(of);
        let (one, those) = if parts.contains(&Filter::Types(crate::Types::CREATURE)) {
            ("creature", "creatures")
        } else {
            ("permanent", "permanents")
        };
        format!(
            "that player copies {spell} for each other {one} they control that the spell could \
             target. Each copy targets a different one of those {those}"
        )
    }

    /// "That player copies that spell for each other Golem that spell could target. Each copy targets
    /// a different one of those Golems": Precursor Golem's, whoever controls the permanents. "Other"
    /// is than the one the spell targets.
    fn copy_for_each_of_all(&mut self, of: Objects, among: Objects) -> String {
        let could = |part: &Filter| matches!(part, Filter::CouldBeTargetedBy(_));
        let kind = Kind::Permanent;
        let described = if let Objects::All {
            filter: Filter::All(parts),
            ..
        } = among
        {
            let mut noun = Noun::default();
            for &part in parts.iter().filter(|part| !could(part)) {
                self.add(&mut noun, part, kind);
            }
            noun
        } else {
            Noun::default()
        };
        let (one, those) = (described.singular(kind), described.plural(kind));
        let spell = self.taken_spell(of);
        format!(
            "that player copies {spell} for each other {one} that spell could target. Each copy \
             targets a different one of those {those}"
        )
    }

    /// "Choose target spell. Copy that spell for each other permanent or player the spell could
    /// target. Each copy targets a different one of those permanents and players": Radiate's.
    fn copy_for_each_other(&mut self, of: Objects) -> Vec<String> {
        let either = matches!(of, Objects::Target(n)
        if self.targets.get(n.index()).is_some_and(|spec| {
            spec.kind == crate::TargetKind::SpellOrAbility
        }));
        let what = if either { "spell or ability" } else { "spell" };
        let spell = self.taken_spell(of);
        vec![
            format!("choose {spell}"),
            format!("copy that {what} for each other permanent or player the {what} could target"),
            "each copy targets a different one of those permanents and players".to_owned(),
        ]
    }

    /// "Choose one of those creatures. Copy that spell. The copy targets the chosen creature": of
    /// the creatures the spell could target, which the ability's condition has named.
    fn choose_then_copy(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among: Objects::Other(Objects::All { filter, .. }),
                ..
            },
            Effect::OnStack(StackEffect::CopyTargeting {
                of,
                to: Objects::Those,
            }),
        ] = effects
        else {
            return None;
        };
        let Filter::All(parts) = filter else {
            return None;
        };
        if !(parts.contains(&Filter::Types(crate::Types::CREATURE))
            && (parts.iter())
                .any(|&part| matches!(part, Filter::CouldBeTargetedBy(spell) if *spell == *of)))
        {
            return None;
        }
        Some(vec![
            "choose one of those creatures".to_owned(),
            format!("copy {}", self.taken_spell(*of)),
            "the copy targets the chosen creature".to_owned(),
        ])
    }

    /// "You may copy it. If you do, those spells gain wither. You may choose new targets for the
    /// copy": what the spell and its copy are given is said before the copy's targets.
    fn copy_then_give_both(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            may @ Effect::May {
                effect:
                    Effect::CopySpell {
                        spells: Objects::TriggeredOn,
                        new_targets: true,
                        ..
                    },
                ..
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Modify {
                        objects: Objects::And(Objects::TriggeredOn, Objects::Those),
                        modifications: [Modification::AddKeywords(keywords)],
                        duration: crate::Duration::Indefinite,
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(may);
        if let Some(first) = clauses.first_mut() {
            *first = first.replacen("copy that spell", "copy it", 1);
        }
        let given = super::super::words::list(&super::super::words::keywords(*keywords), "and");
        clauses.insert(1, format!("if you do, those spells gain {given}"));
        Some(clauses)
    }

    /// "That player may pay any amount of mana. This Aura deals 2 damage to that player. Prevent X
    /// of that damage": the payment and then the prevention come before the damage in the
    /// definition, since a shield begins before what it prevents, and Oracle text says the damage
    /// first ([`crate::Prevention::OfThisDamage`]).
    fn paid_to_prevent_this(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::MayPay { player, cost },
            prevent @ Effect::PreventDamage {
                prevention: crate::Prevention::OfThisDamage(crate::effect::Amount::X),
                ..
            },
            dealt @ Effect::DealDamage { .. },
        ] = *effects
        else {
            return None;
        };
        if !cost.parts().is_empty() {
            return None;
        }
        self.may = true;
        let mut clauses =
            vec![self.clause(player, ("pay", "pays"), |_| "any amount of mana".into())];
        clauses.extend(self.effect_clauses(&dealt));
        clauses.extend(self.effect_clauses(&prevent));
        Some(clauses)
    }

    /// A sequence's clauses. "X can't be greater than ..." follows what is done with the X paid.
    pub(in crate::render) fn sequence_bounding_x(&mut self, effects: &[Effect]) -> Vec<String> {
        if let Some(clauses) = self.paid_to_prevent_this(effects) {
            return clauses;
        }
        let mut clauses = self
            .taking_a_spell(effects)
            .unwrap_or_else(|| self.sequence(effects));
        if let [Effect::MayPayBoundedX { max, .. }, ..] = effects {
            clauses.push(format!("X can't be greater than {}", self.amount(**max)));
        }
        clauses
    }

    /// The clauses of a sequence that takes a spell and is worded as a whole.
    pub(super) fn taking_a_spell(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.take_and_retarget(effects)
            .or_else(|| self.choose_then_flip(effects))
            .or_else(|| self.choose_then_copy(effects))
            .or_else(|| self.copy_then_give_both(effects))
            .or_else(|| self.measured_by_choice(effects))
    }

    /// "Target opponent gains control of any number of target permanents you control. Draw a
    /// card for each one they gained control of this way": a change of control, then a draw
    /// that counts the same targets.
    pub(in crate::render) fn draw_for_control_given(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            given @ Effect::Modify {
                objects,
                modifications: [Modification::ControlBy(to)],
                ..
            },
            Effect::Draw {
                player: Players::You,
                count: Amount::Count(counted),
            },
        ] = effects
        else {
            return None;
        };
        let Objects::Matching(among, Filter::Not(Filter::Whose(Players::You))) = **counted else {
            return None;
        };
        if *among != *objects || **to == Players::You {
            return None;
        }
        let mut clauses = self.effect(given);
        clauses.push("draw a card for each one they gained control of this way".to_owned());
        Some(clauses)
    }

    fn take_and_retarget(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::OnStack(StackEffect::GainControl { of }),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: again,
                how: TargetChange::ChooseNew,
            }),
        ] = *effects
        else {
            return None;
        };
        if of != again {
            return None;
        }
        let taken = self.taken_spell(of);
        Some(vec![format!(
            "gain control of {taken} and you may choose new targets for {}",
            self.objects(of)
        )])
    }

    /// A target spell that a coin flip decides about either way is chosen before the flip.
    fn choose_then_flip(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::FlipCoin(Players::You),
            Effect::If {
                condition: Condition::WonFlip,
                then,
                otherwise: Some(&Effect::Counter(Objects::Target(spell))),
            },
        ] = *effects
        else {
            return None;
        };
        if !self.targets.get(spell.index())?.kind.spells() {
            return None;
        }
        // Only where winning acts on the spell too: otherwise the text names it where it is
        // countered.
        let mut acts = false;
        then.walk(&mut |node| {
            acts |= matches!(node, crate::Node::Objects(&Objects::Target(of)) if of == spell);
        });
        if !acts {
            return None;
        }
        let phrase = self.target(spell)?;
        let mut clauses = vec![format!("choose {phrase}, then flip a coin")];
        clauses.extend(self.effect(&Effect::If {
            condition: Condition::WonFlip,
            then,
            otherwise: None,
        }));
        let lost = self.condition(Condition::Not(&Condition::WonFlip));
        clauses.push(format!("if {lost}, counter that spell"));
        Some(clauses)
    }
}

/// Names the card of an exiled spell as the delayed ability about it does: "if that card is
/// exiled, remove a delay counter from it. If the card has no delay counters on it, the player puts
/// it onto the stack".
pub(in crate::render) fn name_exiled_spell(clauses: &mut [String]) {
    const CARD: &str = "that card";
    let mut named = false;
    for clause in clauses {
        if let Some((kind, rest)) = (clause.strip_prefix("if there are no "))
            .and_then(|rest| rest.split_once(" counters on that card"))
        {
            *clause = format!("if the card has no {kind} counters on it{rest}");
        }
        if !named && let Some((first, rest)) = clause.split_once(CARD) {
            *clause = format!("{first}{CARD}{}", rest.replace(CARD, "it"));
            named = true;
        } else {
            *clause = clause.replace(CARD, "it");
        }
    }
}
