//! "[Instruction]. If [condition], you may [alternative] instead." written from the three
//! instructions that carry it: the first sentence's instruction, a conditional "may"
//! alternative, and the first instruction again when the alternative was not done. And
//! "[Instruction]. If this spell was kicked, [alternative] instead." of an instruction that
//! depends on a cost paid as the spell was cast.

use vellum_card::DamageInstruction;
mod chosen_power;
mod may;
mod printed;

use std::fmt::Write as _;
use vellum_card::KeepEffect;

use super::super::Ctx;
use super::super::effects::choose::YOU_CHOOSE;
use super::super::filters::Kind;
use super::super::words::number;
use crate::continuous::Modification;
use crate::cost::CastingKind;
use crate::effect::{Amount, Condition, Effect, LibraryRest, Objects, Players, PutTo, Taken};
use crate::{Found, Zone};

impl Ctx {
    /// A voluntary action followed by the consequence of accepting or declining it.
    pub(super) fn optional_cost(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        use crate::{Found, LibraryPosition, Recipients};
        let [
            Effect::May { player, effect },
            Effect::If {
                condition,
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        match (*player, *effect, condition, *then) {
            (
                Players::ControllerOf(object),
                Effect::DealDamage {
                    to: Recipients::Players(recipient),
                    amount: Amount::Power(Objects::This),
                },
                Condition::Not(Condition::Did),
                Effect::Destroy {
                    objects,
                    regeneration,
                },
            ) if player == recipient && object == *objects => {
                let mut clauses = self.destroy(*objects, *regeneration);
                write!(
                    clauses.first_mut()?,
                    " unless its controller has {} deal damage to them equal to his power",
                    self.this
                )
                .ok()?;
                Some(clauses)
            }
            (
                Players::You,
                Effect::Search {
                    found: Found::OntoBattlefieldTappedWithoutShuffle,
                    ..
                },
                Condition::Did,
                Effect::Sequence(
                    [
                        Effect::PutIntoLibrary {
                            objects: Objects::This,
                            position: LibraryPosition::Bottom,
                        },
                        Effect::Shuffle {
                            player: Players::You,
                        },
                    ],
                ),
            ) => {
                let mut clauses = self.effect(&effects[0]);
                clauses.push(format!("if you search your library this way, put {} on the bottom of its owner's library, then shuffle", self.this));
                Some(clauses)
            }
            _ => None,
        }
    }

    /// "[Instruction]. If this spell was kicked, [alternative] instead." of "if kicked,
    /// [alternative], otherwise [instruction]": the instruction is written first, so that it
    /// introduces the target, and the alternative names it again as "that creature" with
    /// "instead" last (Vicious Offering). An alternative that names no target leads with
    /// "instead": "If this spell was kicked, instead search your library for up to two basic
    /// land cards ..." (Primal Growth). "If this spell's additional cost was paid" reads the
    /// same way: "Draw two cards. If this spell's additional cost was paid, instead shuffle
    /// your graveyard into your library ..." (Spirit Water Revival).
    pub(super) fn instead_if_paid(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if let Some(clauses) = self
            .twice_that_damage_instead(condition, then, otherwise)
            .or_else(|| self.instead_by_choice(condition, then, otherwise))
            .or_else(|| self.instead_of_tokens(condition, then, otherwise))
            .or_else(|| self.found_enters_instead(condition, then, otherwise))
            .or_else(|| self.longer_look_instead(condition, then, otherwise))
            .or_else(|| self.revealed_elsewhere(condition, then, otherwise))
        {
            return Some(clauses);
        }
        let instruction = otherwise.filter(|_| says_instead(condition))?;
        let mut clauses = self.effect(instruction);
        // "[Search for a basic land card]. If evidence was collected, instead search [for a
        // creature or land card]. Reveal that card, put it into your hand, then shuffle.": two
        // searches that differ only in what they look for share what follows.
        let shared_reveal = matches!(
            (then, instruction),
            (
                Effect::Search {
                    found: crate::Found::RevealToHand,
                    ..
                },
                Effect::Search {
                    found: crate::Found::RevealToHand,
                    ..
                }
            )
        );
        if shared_reveal {
            let first = clauses.first_mut()?;
            first.truncate(first.find(", reveal")?);
        }
        if matches!(
            then,
            Effect::Search {
                found: crate::Found::RevealOneOfEachToHand,
                ..
            }
        ) && matches!(
            instruction,
            Effect::Search {
                found: crate::Found::RevealToHand,
                ..
            }
        ) {
            // Both branches share the reveal, move and shuffle after the search.
            let first = clauses.first_mut()?;
            first.truncate(first.find(", reveal")?);
        }
        // "If mana from a Treasure was spent to activate this ability, put a +1/+1 counter on this
        // creature instead."
        let ends_with_instead =
            matches!(then, Effect::Modify { .. }) || !matches!(condition, Condition::Paid(_));
        let condition = self.condition(condition);
        if let Some(clause) = Self::base_size_instead(&condition, then, instruction) {
            clauses.push(clause);
            return Some(clauses);
        }
        let mut alternative = self.effect(then);
        if shared_reveal {
            let first = alternative.first_mut()?;
            first.truncate(first.find(", reveal")?);
            prefix_first(&mut alternative, &format!("if {condition}, instead "));
            clauses.extend(alternative);
            clauses.push("reveal that card, put it into your hand, then shuffle".to_owned());
            return Some(clauses);
        }
        let first = alternative.first_mut()?;
        // The target was named in the instruction, so the alternative's "it" is "that
        // creature".
        if let Some(rest) = first.strip_prefix("it ")
            && let Some(&spec) = self.targets.first()
        {
            let noun = self.target_phrase(spec);
            let noun = noun.strip_prefix("target ").unwrap_or(&noun).to_owned();
            *first = format!("that {noun} {rest}");
            alternative.last_mut()?.push_str(" instead");
            prefix_first(&mut alternative, &format!("if {condition}, "));
        } else if ends_with_instead {
            // "Creatures your opponents control get -2/-2 until end of turn instead": a
            // clause whose subject is what changes ends with "instead" too.
            alternative.last_mut()?.push_str(" instead");
            prefix_first(&mut alternative, &format!("if {condition}, "));
        } else {
            // Before an alternative that leads with "instead", Oracle text names the card
            // the instruction found: "put that card onto the battlefield" (Primal Growth).
            for clause in &mut clauses {
                *clause = clause.replacen(
                    " it onto the battlefield",
                    " that card onto the battlefield",
                    1,
                );
            }
            prefix_first(&mut alternative, &format!("if {condition}, instead "));
        }
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Look at the top four cards of your library. If this spell was bargained, look at the top
    /// eight cards of your library instead. Put two of them into your hand and ..." (Farsight
    /// Ritual): two looks that differ only in how many cards they see are one instruction, so
    /// what is done with the cards is said once, after both numbers.
    fn longer_look_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            &Effect::Dig {
                player,
                library,
                look,
                take: Taken::Choose(choose),
                top,
                top_optional,
                rest,
            },
            Some(
                instruction @ &Effect::Dig {
                    player: same_player,
                    library: same_library,
                    look: fewer,
                    take: Taken::Choose(same_choose),
                    top: same_top,
                    top_optional: same_optional,
                    rest: same_rest,
                },
            ),
        ) = (then, otherwise)
        else {
            return None;
        };
        if look == fewer
            || (player, library) != (same_player, same_library)
            || (choose.count, choose.up_to, choose.filter, choose.to)
                != (
                    same_choose.count,
                    same_choose.up_to,
                    same_choose.filter,
                    same_choose.to,
                )
            || choose.different.is_some()
            || same_choose.different.is_some()
            || (top, top_optional, rest) != (same_top, same_optional, same_rest)
        {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let longer = self.effect(then);
        let condition = self.condition(condition);
        let looks = longer.first()?;
        clauses.insert(1, format!("if {condition}, {looks} instead"));
        Some(clauses)
    }

    /// "Look at the top twenty cards of your library. You may reveal up to two creature cards
    /// from among them. If this spell was bargained, put the revealed cards onto the
    /// battlefield. Otherwise, put the revealed cards into your hand. Then shuffle" (Thunderous
    /// Debut): two looks that differ only in where the chosen cards go share the look, the
    /// reveal and the shuffle.
    fn revealed_elsewhere(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            &Effect::Dig {
                player: Players::You,
                library: None,
                look,
                take: Taken::Choose(onto),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Shuffled,
            },
            Some(
                instruction @ &Effect::Dig {
                    player: Players::You,
                    library: None,
                    look: same_look,
                    take: Taken::Choose(into),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Shuffled,
                },
            ),
        ) = (then, otherwise)
        else {
            return None;
        };
        if look != same_look
            || onto.to != (PutTo::Battlefield { tapped: false })
            || into.to != (PutTo::Hand { reveal: true })
            || !onto.up_to
            || onto.count < 2
            || (onto.count, onto.up_to, onto.filter) != (into.count, into.up_to, into.filter)
            || onto.different.is_some()
            || into.different.is_some()
        {
            return None;
        }
        let looks = self.effect(instruction).into_iter().next()?;
        let kind = Kind::Card(None);
        let cards = self.noun(onto.filter, kind).plural(kind);
        let count = number(onto.count);
        let condition = self.condition(condition);
        Some(vec![
            looks,
            format!("you may reveal up to {count} {cards} from among them"),
            format!("if {condition}, put the revealed cards onto the battlefield"),
            "otherwise, put the revealed cards into your hand".to_owned(),
            "then shuffle".to_owned(),
        ])
    }

    /// "If [condition], it has base power and toughness 1/1 until end of turn instead": the
    /// alternative adds the same types to the same target as the instruction, so only the
    /// size differs.
    fn base_size_instead(condition: &str, then: &Effect, instruction: &Effect) -> Option<String> {
        let (
            &Effect::Modify {
                objects: Objects::Target(spec),
                modifications:
                    [
                        Modification::AddTypes(types),
                        Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
                    ],
                duration: crate::Duration::EndOfTurn,
            },
            &Effect::Modify {
                objects: Objects::Target(same),
                modifications:
                    [
                        Modification::AddTypes(same_types),
                        Modification::SetBasePt(..),
                    ],
                duration: crate::Duration::EndOfTurn,
            },
        ) = (then, instruction)
        else {
            return None;
        };
        (spec == same && types == same_types).then(|| {
            format!(
                "if {condition}, it has base power and toughness {power}/{toughness} until end \
                 of turn instead"
            )
        })
    }

    /// "[Instruction]. If this spell was cast from a graveyard, [alternative] instead.": a
    /// search that ends somewhere else ("put that card onto the battlefield instead. Then
    /// shuffle"), or more of the same tokens ("instead create X of those tokens, where X is
    /// ...").
    pub(super) fn instead_from_graveyard(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (Condition::CastFrom(Objects::This, Zone::Graveyard), Some(instruction)) =
            (condition, otherwise)
        else {
            return None;
        };
        let lead = "if this spell was cast from a graveyard,";
        match (then, instruction) {
            (
                &Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::ThatCardOntoBattlefield,
                },
                &Effect::Search {
                    player: same_player,
                    filter: same_filter,
                    count: same_count,
                    found: Found::RevealToHand,
                },
            ) if (player, filter, count) == (same_player, same_filter, same_count) => {
                let mut clauses = self.effect(instruction);
                let last = clauses.last_mut()?;
                last.truncate(last.find(", then shuffle")?);
                clauses.push(format!("{lead} put that card onto the battlefield instead"));
                clauses.push("then shuffle".to_owned());
                Some(clauses)
            }
            (
                &Effect::CreateTokens {
                    token,
                    count: many @ Amount::Count(_),
                    ..
                },
                &Effect::CreateTokens { token: same, .. },
            ) if std::ptr::eq(token, same) => {
                let mut clauses = self.effect(instruction);
                let many = self.amount(many);
                clauses.push(format!(
                    "{lead} instead create X of those tokens, where X is {many}"
                ));
                Some(clauses)
            }
            _ => None,
        }
    }

    /// "Target creature gets -1/-0 until end of turn. It gets -4/-0 until end of turn instead if
    /// you control an outlaw." Otherwise the flashback cost it gives.
    fn size_or_flashback_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        instruction: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Effect::Modify {
                objects: Objects::Target(spec),
                modifications: [Modification::ModifyPt(..)],
                duration,
            },
            Effect::Modify {
                objects,
                modifications: [Modification::ModifyPt(..)],
                duration: same,
            },
        ) = (then, instruction)
        else {
            return self
                .counter_instead(condition, then, instruction)
                .or_else(|| self.flashback_instead_if(condition, then, Some(instruction)));
        };
        if *objects != Objects::Target(*spec) || duration != same {
            return self.flashback_instead_if(condition, then, Some(instruction));
        }
        let mut clauses = self.effect(instruction);
        let mut alternative = self.effect(then);
        let condition = self.condition(condition);
        let last = alternative.last_mut()?;
        let _ = write!(last, " instead if {condition}");
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Return target permanent you control to its owner's hand. If it has unearth, instead exile
    /// it, then return that card to its owner's hand."
    fn instead_exile_then_return(
        &mut self,
        condition: Condition,
        then: &Effect,
        instruction: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Effect::Sequence(
                [
                    Effect::Exile(Objects::Target(exiled)),
                    Effect::ReturnToHand(Objects::Those),
                ],
            ),
            Effect::ReturnToHand(Objects::Target(returned)),
        ) = (then, instruction)
        else {
            return None;
        };
        if exiled != returned || self.target_is_plural(*returned) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, instead exile it, then return that card to its owner's hand"
        ));
        Some(clauses)
    }

    /// "[Keep and sacrifice the rest]. If [condition], you choose the permanents for each
    /// player instead." Mythos of Snapdax.
    pub(super) fn instead_you_choose(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let &Effect::Keep(KeepEffect::ByType {
            players,
            among,
            types,
            chosen_by_you: true,
        }) = then
        else {
            return None;
        };
        let Some(
            each_their_own @ &Effect::Keep(KeepEffect::ByType {
                players: same_players,
                among: same_among,
                types: same_types,
                chosen_by_you: false,
            }),
        ) = otherwise
        else {
            return None;
        };
        if (players, among, types) != (same_players, same_among, same_types) {
            return None;
        }
        let mut clauses = self.effect(each_their_own);
        let condition = self.condition(condition);
        clauses.push(format!("if {condition}, {YOU_CHOOSE} instead"));
        Some(clauses)
    }

    /// "[Instruction]. If [condition], [alternative] instead." of "if [condition],
    /// [alternative], otherwise [instruction]", where the two differ only in their numbers:
    /// the same base power and toughness, or twice the damage. Or in the flashback cost they give
    /// ([`Ctx::flashback_instead_if`]).
    pub(super) fn instead_of_same(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let instruction = otherwise?;
        if let Some(clauses) = self.instead_exile_then_return(condition, then, instruction) {
            return Some(clauses);
        }
        if let Some(clauses) = self.exile_instead_of_destroying(condition, then, instruction) {
            return Some(clauses);
        }
        match (then, instruction) {
            // "[Search ..., reveal it, then shuffle and put that card on top.] If you control a
            // Dragon, put that card onto the battlefield tapped instead."
            (
                &Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::OntoBattlefieldTapped,
                },
                &Effect::Search {
                    player: same_player,
                    filter: same_filter,
                    count: same_count,
                    found: Found::RevealOnTopAfterShuffle,
                },
            ) if (player, filter, count) == (same_player, same_filter, same_count)
                && count == Amount::Fixed(1) =>
            {
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                clauses.push(format!(
                    "if {condition}, put that card onto the battlefield tapped instead"
                ));
                Some(clauses)
            }
            // "Return target creature card from your graveyard to your hand. If you gained 7 or
            // more life this turn, return that card to the battlefield instead."
            (
                Effect::ReturnToBattlefield(Objects::Target(spec)),
                Effect::ReturnToHand(Objects::Target(same)),
            ) if spec == same
                && matches!(
                    condition,
                    Condition::Compare(
                        Amount::Tally(
                            Players::You,
                            crate::Tally::LifeGained,
                            crate::Span::ThisTurn
                        ),
                        ..
                    )
                )
                && self
                    .targets
                    .get(same.index())
                    .is_some_and(|spec| spec.kind == crate::TargetKind::GraveyardCard) =>
            {
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                clauses.push(format!(
                    "if {condition}, return that card to the battlefield instead"
                ));
                Some(clauses)
            }
            // "Counter target spell unless its controller pays {2}. If a Dragon was beheld,
            // counter that spell unless its controller pays {4} instead."
            (
                &Effect::Unless {
                    effect: &Effect::Counter(Objects::Target(spec)),
                    player,
                    ..
                },
                &Effect::Unless {
                    effect: &Effect::Counter(Objects::Target(same)),
                    player: same_player,
                    ..
                },
            ) if spec == same && player == same_player => {
                let noun = self.named_target_noun(spec.index())?;
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                let mut alternative = self.effect(then);
                let first = alternative.first_mut()?;
                let paid = first.find(" unless ")?;
                *first = format!("counter that {noun}{}", &first[paid..]);
                alternative.last_mut()?.push_str(" instead");
                prefix_first(&mut alternative, &format!("if {condition}, "));
                clauses.extend(alternative);
                Some(clauses)
            }
            (
                Effect::Modify {
                    objects: Objects::Target(spec),
                    modifications: [Modification::SetBasePt(..)],
                    duration,
                },
                Effect::Modify {
                    objects,
                    modifications: [Modification::SetBasePt(..)],
                    duration: same,
                },
            ) if *objects == Objects::Target(*spec) && duration == same => {
                let noun = self.named_target_noun(spec.index())?;
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                let mut alternative = self.effect(then);
                let first = alternative.first_mut()?;
                if let Some(rest) = first.strip_prefix("it ") {
                    *first = format!("that {noun} {rest}");
                }
                alternative.last_mut()?.push_str(" instead");
                prefix_first(&mut alternative, &format!("if {condition}, "));
                clauses.extend(alternative);
                Some(clauses)
            }
            (
                &Effect::Damage(DamageInstruction::DealDamageFromExcess { from, to, amount }),
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: source,
                    to: recipient,
                    amount: base,
                }),
            ) if from == source && to == recipient && amount == base => {
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                clauses.push(format!(
                    "if {condition}, excess damage is dealt to that creature's controller instead"
                ));
                Some(clauses)
            }
            (
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from,
                    to,
                    amount: Amount::Times(2, doubled),
                }),
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: source,
                    to: recipient,
                    amount,
                }),
            ) if *to == crate::Recipients::Permanents(from)
                && from == source
                && to == recipient
                && *doubled == amount =>
            {
                let mut clauses = self.effect(instruction);
                let condition = self.condition(condition);
                clauses.push(format!(
                    "if {condition}, it deals twice that much damage to itself instead"
                ));
                Some(clauses)
            }
            _ => self.size_or_flashback_instead(condition, then, instruction),
        }
    }

    /// "Target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a
    /// +1/+1 counter on it instead." Also "put a +1/+1 counter on target creature you control. If
    /// that creature is a Human, put two +1/+1 counters on it instead."
    fn counter_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        instruction: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Effect::AddCounters {
                objects: Objects::Target(spec),
                ..
            },
            Effect::Modify {
                objects: Objects::Target(same),
                ..
            }
            | Effect::AddCounters {
                objects: Objects::Target(same),
                ..
            },
        ) = (then, instruction)
        else {
            return None;
        };
        if spec != same {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        let mut alternative = self.effect(then);
        alternative.last_mut()?.push_str(" instead");
        prefix_first(&mut alternative, &format!("if {condition}, "));
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Target creature you control deals damage equal to its power to target creature an opponent
    /// controls. If this spell was kicked, the creature you control deals twice that much damage
    /// instead" (Chocobo Kick), of one target that damages something else.
    fn twice_that_damage_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let &Effect::Damage(DamageInstruction::DealDamageFrom {
            from,
            to,
            amount: Amount::Times(2, doubled),
        }) = then
        else {
            return None;
        };
        let instruction = otherwise?;
        let &Effect::Damage(DamageInstruction::DealDamageFrom {
            from: source @ Objects::Target(spec),
            to: recipient,
            amount,
        }) = instruction
        else {
            return None;
        };
        if from != source
            || to != recipient
            || *doubled != amount
            || *to == crate::Recipients::Permanents(from)
        {
            return None;
        }
        let noun = self.named_target_noun(spec.index())?;
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, the {noun} deals twice that much damage instead"
        ));
        Some(clauses)
    }

    /// "Creature", of the target "target creature".
    fn named_target_noun(&mut self, index: usize) -> Option<String> {
        let spec = *self.targets.get(index)?;
        let noun = self.target_phrase(spec);
        noun.strip_prefix("target ").map(str::to_owned)
    }
}

/// Whether a card writes "[Instruction]. If [condition], [alternative] instead." of this condition:
/// a cost paid beside the spell's own, or what the activation's mana was.
const fn says_instead(condition: Condition) -> bool {
    matches!(
        condition,
        Condition::Paid(
            CastingKind::Kicker
                | CastingKind::SecondKicker
                | CastingKind::Mayhem
                | CastingKind::Additional
                | CastingKind::Gift
                | CastingKind::Evidence
                | CastingKind::Bargain
                | CastingKind::Teamwork
                | CastingKind::Emerge,
        ) | Condition::ActivationSpentFrom(_)
            | Condition::Compare(
                crate::Amount::Paid(crate::PaidAmount::ActivationColorsSpent),
                ..
            )
    )
}

/// Puts `words` before the first of `clauses`.
fn prefix_first(clauses: &mut [String], words: &str) {
    if let Some(first) = clauses.first_mut() {
        first.insert_str(0, words);
    }
}
