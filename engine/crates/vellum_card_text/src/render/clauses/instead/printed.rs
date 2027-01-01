//! "[Instruction]. If [condition], [alternative] instead." and "[Instruction]. [Alternative]
//! instead if [condition]." of an ability whose face records that its card words it so
//! ([`WordPlace::Instead`]), whatever the two instructions are.

use crate::ability::Ability;
use crate::cost::CastingKind;
use crate::definition::WordPlace;
use crate::effect::{
    Amount, Choose, Condition, Effect, Found, Objects, Players, Prevention, Recipients, Taken,
};
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;
use vellum_card::DamageInstruction;

impl Ctx {
    /// "Destroy target attacking creature. If that creature is a Demon, exile it instead": "if
    /// [condition], exile it, otherwise destroy it" of one target.
    pub(super) fn exile_instead_of_destroying(
        &mut self,
        condition: Condition,
        then: &Effect,
        instruction: &Effect,
    ) -> Option<Vec<String>> {
        let (
            &Effect::Exile(Objects::Target(spec)),
            &Effect::Destroy {
                objects: Objects::Target(same),
                ..
            },
        ) = (then, instruction)
        else {
            return None;
        };
        if spec != same || !matches!(condition, Condition::Is(..)) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!("if {condition}, exile it instead"));
        Some(clauses)
    }

    /// How the face the text is of words the instruction of `ability` that replaces another.
    pub(in crate::render) fn instead_place(&self, ability: &Ability) -> Option<WordPlace> {
        let face = self.face?;
        let index = (face.abilities.iter()).position(|a| std::ptr::eq(a, ability))?;
        (face.flavor_words.iter())
            .find(|f| f.ability.index() == index && matches!(f.place, WordPlace::Instead { .. }))
            .map(|f| f.place)
    }

    /// An alternative that is about the tokens of the instruction it replaces.
    pub(super) fn instead_of_tokens(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        self.sacrificed_tokens_instead(condition, then, otherwise)
            .or_else(|| self.more_tokens_instead(condition, then, otherwise))
            .or_else(|| self.rolled_tokens_instead(condition, then, otherwise))
    }

    /// "Create two 1/1 green Saproling creature tokens. If this spell was kicked, create four
    /// of those tokens instead": a kicked spell that makes another number of the same tokens,
    /// arriving the same way, refers to them rather than describing them again.
    fn more_tokens_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Paid(CastingKind::Kicker),
            &Effect::CreateTokens {
                player,
                token,
                count: Amount::Fixed(more),
                arrival,
            },
            Some(
                instruction @ &Effect::CreateTokens {
                    player: same_player,
                    token: same_token,
                    count: Amount::Fixed(_),
                    arrival: same_arrival,
                },
            ),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        if player != same_player || arrival != same_arrival || !std::ptr::eq(token, same_token) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, create {} of those tokens instead",
            number(more)
        ));
        Some(clauses)
    }

    /// "Search ... for up to five Doctor cards, reveal them, and put them into your hand. ... If
    /// this spell was kicked, put those cards onto the battlefield instead of putting them into
    /// your hand": the same search, whose finds enter the battlefield if the spell was kicked.
    pub(super) fn found_enters_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Paid(CastingKind::Kicker),
            &Effect::SearchZones {
                searcher: Players::You,
                zones,
                filter,
                count: Amount::Fixed(count @ 2..),
                found: Found::OntoBattlefield,
                either,
                ..
            },
            Some(instruction),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        let &Effect::SearchZones {
            searcher: Players::You,
            zones: hand_zones,
            filter: hand_filter,
            count: Amount::Fixed(hand_count),
            found: Found::RevealToHand,
            either: hand_either,
            ..
        } = instruction
        else {
            return None;
        };
        if (zones, filter, count, either) != (hand_zones, hand_filter, hand_count, hand_either) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, put those cards onto the battlefield instead of putting them into \
             your hand"
        ));
        Some(clauses)
    }

    /// The two sentences of "if [condition], [then], otherwise [otherwise]" as its card words
    /// them. The replaced instruction is written first, so that it names the targets.
    pub(in crate::render) fn printed_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let otherwise = otherwise?;
        let WordPlace::Instead { condition_last } = self.instead.take()? else {
            return None;
        };
        let mut clauses = self.effect(otherwise);
        let condition_checked = condition;
        let condition = said_of_you(self.condition(condition));
        if let (
            Effect::DealDamage {
                to,
                amount: Amount::Divided { spec, .. },
            },
            Effect::DealDamage {
                to: same,
                amount: Amount::Fixed(n),
            },
        ) = (otherwise, then)
            && to == same
            && *to == Recipients::target(*spec)
            && self
                .targets
                .get(spec.index())
                .is_some_and(|target| target.kind == crate::TargetKind::PermanentOrPlayer)
            && !condition_last
        {
            clauses.push(format!(
                "if {condition}, instead {} deals {n} damage to each of those permanents and/or players",
                self.this_word()
            ));
            return Some(clauses);
        }
        if !condition_last && let Some(takes) = self.more_taken(then, otherwise) {
            clauses.push(format!("if {condition}, {takes}"));
            return Some(clauses);
        }
        if !condition_last && let Some(reveals) = self.more_revealed(then, otherwise) {
            clauses.insert(clauses.len() - 1, format!("if {condition}, {reveals}"));
            return Some(clauses);
        }
        let mut alternative = self.effect(then);
        // "If that creature is white or blue, it deals 4 damage to it instead": a condition on
        // the target itself keeps the recipient.
        if !damages_the_checked_target(&condition_checked, then) {
            self.name_target_again(then, &mut alternative);
        }
        if condition_last && self.this.starts_with("this ") {
            self.name_again(then, otherwise, &mut alternative);
        }
        name_sacrificed_again(then, otherwise, &mut alternative);
        let last = alternative.last_mut()?;
        last.push_str(" instead");
        if condition_last {
            last.push_str(" if ");
            last.push_str(&condition);
        } else {
            alternative
                .first_mut()?
                .insert_str(0, &format!("if {condition}, "));
        }
        // "Instead prevent all combat damage that ... by creatures your opponents control."
        if let Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::All,
            ..
        }) = then
            && !condition_last
        {
            let first = alternative.first_mut()?;
            *first =
                first
                    .trim_end_matches(" instead")
                    .replacen(", prevent ", ", instead prevent ", 1);
        }
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Put up to two creature cards from among the revealed cards into your hand instead of one",
    /// of a look at revealed cards that differs from the one before it in how many may be taken.
    fn more_taken(&mut self, then: &Effect, otherwise: &Effect) -> Option<String> {
        if let (
            Effect::Dig {
                player,
                library,
                look,
                take: crate::Taken::ChooseRevealed(base),
                top,
                top_optional,
                rest,
            },
            Effect::Dig {
                player: same_player,
                library: same_library,
                look: same_look,
                take: crate::Taken::ChooseRevealed(alt),
                top: same_top,
                top_optional: same_opt,
                rest: same_rest,
            },
        ) = (otherwise, then)
            && player == same_player
            && library == same_library
            && look == same_look
            && top == same_top
            && top_optional == same_opt
            && rest == same_rest
            && base.filter == alt.filter
            && base.to == alt.to
            && base.different == alt.different
            && base.count == 1
        {
            let takes = self
                .dig_choose(*same_player, **alt)
                .replace("from among them", "from among the revealed cards");
            return Some(format!("{takes} instead of one"));
        }
        None
    }

    /// "You may instead reveal two creature and/or land cards from among them and put them into
    /// your hand", of a look that differs from the one before it in how many cards may be taken
    /// alone. Taking fewer is what the sentence before allows, so the look offers "up to" the
    /// greater number, and what becomes of the rest is said once, after both.
    fn more_revealed(&mut self, then: &Effect, otherwise: &Effect) -> Option<String> {
        let (
            &Effect::Dig {
                player: Players::You,
                library: None,
                look,
                take: Taken::Choose(alt),
                top: 0,
                rest,
                ..
            },
            &Effect::Dig {
                player: Players::You,
                library: None,
                look: same_look,
                take: Taken::Choose(base),
                top: 0,
                rest: same_rest,
                ..
            },
        ) = (then, otherwise)
        else {
            return None;
        };
        let more = Choose { count: 1, ..*alt };
        if look != same_look
            || rest != same_rest
            || !base.is_may_reveal_into_hand()
            || !more.is_may_reveal_into_hand()
            || more.filter != base.filter
            || more.different != base.different
            || alt.count < 2
        {
            return None;
        }
        let cards = self.and_or_cards(alt.filter);
        Some(format!(
            "you may instead reveal {} {cards} from among them and put them into your hand",
            number(alt.count)
        ))
    }

    /// Writes the target of `effect`, which the instruction before named, as "that creature"
    /// where `clauses` say "it". Damage that goes to the same target leaves it out.
    fn name_target_again(&mut self, effect: &Effect, clauses: &mut [String]) {
        let [clause, ..] = clauses else {
            return;
        };
        // "Prevent the next 2 damage instead" is of the same target and turn.
        if let Effect::Damage(DamageInstruction::PreventDamage { .. }) = effect {
            if let Some(at) = clause.find(" that would be dealt to it") {
                clause.truncate(at);
            }
            return;
        }
        if let Effect::DealDamage {
            to: Recipients::Permanents(Objects::Target(_)) | Recipients::Both(_, Objects::Target(_)),
            ..
        } = effect
        {
            if let Some(at) = clause.rfind(" to ") {
                clause.truncate(at);
            }
            return;
        }
        // "Destroy those creatures instead": several targets are named again, not "them".
        if let &Effect::Destroy {
            objects: Objects::Target(spec),
            ..
        } = effect
            && self.target_is_plural(spec)
            && let Some(target) = self.targets.get(spec.index())
            && let Some(start) = clause.strip_suffix(" them")
        {
            let kind = Kind::Permanent;
            let those = self.noun(target.filter, kind).plural(kind);
            *clause = format!("{start} those {those}");
            return;
        }
        let (Effect::Modify {
            objects: Objects::Target(spec),
            ..
        }
        | Effect::AddCounters {
            objects: Objects::Target(spec),
            ..
        }) = effect
        else {
            return;
        };
        let Some(noun) = self.named_target_noun(spec.index()) else {
            return;
        };
        if let Some(rest) = clause.strip_prefix("it ") {
            *clause = format!("that {noun} {rest}");
        } else if let Some(rest) = clause.strip_suffix(" it") {
            *clause = format!("{rest} that {noun}");
        }
    }

    /// A permanent's alternative that comes before its condition refers back to the sentence it
    /// follows: "It deals 3 damage instead if ..." (Scepter of Empires) and "Create five of
    /// those tokens instead if ..." (Throne of Empires).
    fn name_again(&self, then: &Effect, otherwise: &Effect, clauses: &mut [String]) {
        let [clause, ..] = clauses else {
            return;
        };
        if let (
            Effect::CreateTokens { token, count, .. },
            Effect::CreateTokens {
                token: same_token, ..
            },
        ) = (then, otherwise)
            && std::ptr::eq(*token, *same_token)
            && let Amount::Fixed(count) = count
        {
            *clause = format!("create {} of those tokens", number(*count));
        } else if let Some(rest) = clause.strip_prefix(&format!("{} ", self.this)) {
            *clause = format!("it {rest}");
        }
    }
}

/// "That player sacrifices two of those creatures of their choice" of an alternative that has the
/// same player sacrifice another number of what the sentence before describes.
fn name_sacrificed_again(then: &Effect, otherwise: &Effect, clauses: &mut [String]) {
    let (
        Effect::SacrificeChosen { player, filter, .. },
        Effect::SacrificeChosen {
            player: same_player,
            filter: same_filter,
            ..
        },
    ) = (then, otherwise)
    else {
        return;
    };
    if player == same_player
        && filter == same_filter
        && let [clause] = clauses
        && let Some((many, described)) = clause.split_once(" creatures of their choice")
        && described.starts_with(" that ")
    {
        *clause = format!("{many} of those creatures of their choice");
    }
}

/// Whether `condition` is about the one target that `then` deals damage to.
fn damages_the_checked_target(condition: &Condition, then: &Effect) -> bool {
    matches!(
        (condition, then),
        (
            Condition::Is(checked @ Objects::Target(_), _),
            Effect::DealDamage {
                to: Recipients::Permanents(damaged),
                ..
            },
        ) if checked == damaged
    )
}

/// "You had a land enter the battlefield under your control this turn", as the second sentence
/// of a landfall spell says of "a land entered the battlefield under your control this turn".
fn said_of_you(condition: String) -> String {
    match condition.strip_prefix("a land entered the battlefield under your control ") {
        Some(when) => format!("you had a land enter the battlefield under your control {when}"),
        None => condition,
    }
}
