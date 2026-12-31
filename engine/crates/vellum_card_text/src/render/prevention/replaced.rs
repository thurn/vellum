//! How lasting effects and static abilities replace or prevent damage: "prevent all combat
//! damage that would be dealt to this creature", "it deals double that damage instead".

use super::super::Ctx;
use super::super::another::another;
use super::super::filters::Kind;
use super::super::filters::zone_of;
use super::super::words::number;
use super::this_turn;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::continuous::{DamageMatch, Duration, Replaced, Replacement, Rewrite};
use crate::effect::{Amount, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// The clause of a static prevention of the damage that `matching` matches
    /// ([`crate::Replaced::Damage`]): "prevent all combat damage that would be dealt to this
    /// creature".
    pub(in crate::render) fn prevented(&mut self, matching: DamageMatch) -> String {
        let damage = damage_kind(matching.combat);
        // "Prevent all combat damage that would be dealt by this creature."
        if matching.to.is_none()
            && let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            return format!(
                "prevent all {damage} that would be dealt by {}",
                self.one_damaged(*one)
            );
        }
        // "Prevent all damage Deserts would deal to this creature and to creatures banded with this
        // creature."
        if let Some(Recipients::Permanents(Objects::All {
            filter: Filter::BandedWithThis,
            ..
        })) = matching.to
        {
            let this = self.this_word();
            let sources = self
                .noun(matching.source, Kind::Permanent)
                .plural(Kind::Permanent);
            return format!(
                "prevent all {damage} {sources} would deal to {this} and to creatures banded with {this}"
            );
        }
        // "Prevent all damage that would be dealt by instant and sorcery spells" names no
        // recipient.
        if matching.to.is_none()
            && matches!(matching.source, Filter::All(each)
                if each.contains(&Filter::InZone(Zone::Stack)))
        {
            let source = self.damage_sources(matching.source);
            return format!("prevent all {damage} that would be dealt by {source}");
        }
        let to = match matching.to {
            None => "a permanent or player".to_owned(),
            // "Prevent all damage that would be dealt to creatures you control."
            Some(crate::Recipients::Permanents(Objects::All { filter, .. })) => {
                self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
            }
            Some(to) => self.one_recipient(to),
        };
        // "Prevent all damage that this creature would deal to snow creatures."
        if matching.to.is_some()
            && let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            let dealer = self.one_damaged(*one);
            return format!("prevent all {damage} that {dealer} would deal to {to}");
        }
        let by = if matching.source == Filter::Any {
            String::new()
        } else {
            let source = self.damage_sources(matching.source);
            // "By creatures it's blocking".
            let source = source.replacen("blocked by it", "it's blocking", 1);
            format!(" by {source}")
        };
        format!("prevent all {damage} that would be dealt to {to}{by}")
    }

    /// "Prevent all combat damage that would be dealt to and dealt by this creature": the
    /// prevention of the damage dealt to an object and, in the same paragraph after it, that of
    /// the damage the object deals.
    pub(in crate::render) fn prevented_to_and_by(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let prevented = |ability: &Ability| match ability.replacement() {
            Some(&Replacement {
                replaces: Replaced::Damage(matching),
                rewrite: Rewrite::PreventAll,
            }) if ability.condition().is_none() => Some(*matching),
            _ => None,
        };
        let (to, by) = (prevented(before)?, prevented(ability)?);
        let combat = to.combat;
        let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = by.source else {
            return None;
        };
        let dealt_to = DamageMatch {
            to: Some(Recipients::Permanents(*one)),
            combat,
            ..DamageMatch::ANY
        };
        let dealt_by = DamageMatch {
            source: by.source,
            combat,
            ..DamageMatch::ANY
        };
        (to == dealt_to && by == dealt_by).then(|| {
            super::super::abilities::sentences(&[format!(
                "prevent all {} that would be dealt to and dealt by {}",
                damage_kind(combat),
                self.one_damaged(*one)
            )])
        })
    }

    /// "This creature", "enchanted creature" or "equipped creature", of damage to or by one.
    pub(in crate::render) fn one_damaged(&mut self, one: Objects) -> String {
        if one == Objects::This {
            self.this_word()
        } else {
            self.objects(one)
        }
    }

    /// The clauses of an [`crate::Effect::ReplaceUntil`]: one, or for [`Rewrite::ExileUntilNextEndStep`]
    /// two, "if a permanent you control would be put into a graveyard from the battlefield this turn,
    /// exile it instead" and "return it to the battlefield under its owner's control at the beginning
    /// of the next end step".
    pub(in crate::render) fn lasting_replacement(
        &mut self,
        replacement: &Replacement,
        duration: Duration,
    ) -> Vec<String> {
        let (Replaced::Dies(&objects), Rewrite::ExileUntilNextEndStep(then)) =
            (replacement.replaces, replacement.rewrite)
        else {
            return vec![self.said_replacement(replacement, duration)];
        };
        let what = (self.noun(objects, Kind::Permanent)).indefinite(Kind::Permanent);
        let (prefix, this_turn) = if duration == Duration::EndOfTurn {
            (String::new(), " this turn")
        } else {
            (self.duration_prefix(duration), "")
        };
        let mut clauses = vec![format!(
            "{prefix}if {what} would be put into a graveyard from the battlefield{this_turn}, exile \
             it instead"
        )];
        clauses.extend(self.delay(then, Some(Objects::Those), Some(false)));
        clauses
    }

    /// The clause of an [`crate::Effect::ReplaceUntil`]: "if a card would be put into your
    /// graveyard from anywhere this turn, exile it instead", or "until end of turn, if you would
    /// put one or more +1/+1 counters on a creature you control, put that many plus one +1/+1
    /// counters on it instead", or of tokens created ([`super::super::replacements::lasting_tokens`]), or "until your next turn,
    /// each creature you control enters with an additional +1/+1 counter on it".
    fn said_replacement(&mut self, replacement: &Replacement, duration: Duration) -> String {
        if let Replaced::NextEnter(objects) = replacement.replaces {
            return self.next_enter(*objects, replacement.rewrite);
        }
        if let (Replaced::RollDie(players), Rewrite::ExtraDieChooseIgnored) =
            (replacement.replaces, replacement.rewrite)
        {
            let (who, they) = self.who_would(players);
            return format!(
                "the next time {who} would roll one or more dice this turn, instead {they} roll that \
                 many dice plus one and you choose one of those rolls to ignore"
            );
        }
        let prefix = self.duration_prefix(duration);
        if let Replaced::Tokens { .. } = replacement.replaces {
            return super::super::replacements::lasting_tokens(
                replacement.rewrite,
                duration,
                &prefix,
            );
        }
        if let Replaced::Counters { .. } = replacement.replaces {
            let count = super::super::replacements::Count::of(replacement.rewrite);
            let clause = self.replaced_number(replacement.replaces, count);
            return format!("{prefix}{clause}");
        }
        if let Replaced::Enters { objects, not_cast } = replacement.replaces {
            return self.lasting_enter(*objects, not_cast, replacement.rewrite, duration, &prefix);
        }
        if let (Replaced::EntersFromExile(&objects), Rewrite::ShuffleIntoLibrary) =
            (replacement.replaces, replacement.rewrite)
        {
            let what = self.noun(objects, Kind::Permanent).plural(Kind::Permanent);
            return format!(
                "{prefix}if one or more {what} would enter from exile or after being cast from \
                 exile, their owners shuffle them into their libraries instead"
            );
        }
        if let (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(n)) =
            (replacement.replaces, replacement.rewrite)
        {
            let clause = self.life_floor(players, n);
            return format!("{prefix}{clause}");
        }
        let (Replaced::PutInto(&objects, zone), Rewrite::ToZone(instead)) =
            (replacement.replaces, replacement.rewrite)
        else {
            return String::new();
        };
        if objects.reads_damaged_by_carried() {
            return "if a creature dealt damage by the targeted creature would die this turn, exile \
                    that creature instead"
                .to_owned();
        }
        let clause = self.replaced_put_into(objects, zone, instead, None);
        if duration == Duration::EndOfTurn {
            return clause
                .replacen(" from anywhere,", " from anywhere this turn,", 1)
                .replacen(" would die,", " would die this turn,", 1);
        }
        format!("{prefix}{clause}")
    }

    /// The clause of an [`crate::Effect::ReplaceDamage`]: "until your next turn, if a source
    /// would deal damage to that player or a permanent that player controls, it deals double
    /// that damage instead".
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the definition check refuses every other change of damage"
    )]
    pub(in crate::render) fn lasting_damage(
        &mut self,
        matching: &DamageMatch,
        rewrite: Rewrite,
        duration: Duration,
    ) -> String {
        let dealt = match rewrite {
            Rewrite::Multiply(n) => Dealt::Times(n),
            Rewrite::Plus(n) => Dealt::Plus(n),
            Rewrite::PlusAmount(amount) => Dealt::PlusAmount(*amount),
            Rewrite::SetDamage(n) => Dealt::Exactly(n),
            // "That creature" is the one chosen just before.
            // "All damage that would be dealt this turn to you and permanents you control is
            // dealt to enchanted creature instead."
            Rewrite::DealtTo(to @ Objects::AttachedTo) if duration == Duration::EndOfTurn => {
                return self.redirected_damage(*matching, to).replacen(
                    "would be dealt to",
                    "would be dealt this turn to",
                    1,
                );
            }
            // "... by unblocked creatures this turn is dealt to this creature instead", "all combat
            // damage that would be dealt to you this turn is dealt to target attacking creature".
            Rewrite::DealtTo(to @ (Objects::This | Objects::Target(_)))
                if duration == Duration::EndOfTurn =>
            {
                let clause = self.redirected_damage(*matching, to);
                // "... to you this turn by target attacking creature is dealt to this creature".
                return if matches!(matching.source, Filter::OneOf(_)) {
                    clause.replacen(" by ", " this turn by ", 1)
                } else {
                    clause.replacen(" is dealt to ", " this turn is dealt to ", 1)
                };
            }
            Rewrite::RedirectAllToController | Rewrite::DealtToPlayer(_) => {
                return self.redirected_from_you_or_to_you(*matching, rewrite);
            }
            // "If damage would be dealt to any creature, you may have that damage dealt to you
            // instead."
            Rewrite::MayBeDealtToYou => {
                let whom = match matching.to {
                    Some(Recipients::Permanents(Objects::All { filter, .. })) => {
                        self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
                    }
                    _ => "permanent".to_owned(),
                };
                let (prefix, damage) =
                    (self.duration_prefix(duration), damage_kind(matching.combat));
                return format!(
                    "{prefix}if {damage} would be dealt to any {whom}, you may have that damage dealt to you instead"
                );
            }
            Rewrite::DealtTo(Objects::Those)
                if matches!(matching.to, Some(Recipients::Both(..)))
                    && duration == Duration::EndOfTurn =>
            {
                let clause = self.redirected_damage_to(*matching, "the chosen permanent");
                return clause.replacen("would be dealt to", "would be dealt this turn to", 1);
            }
            Rewrite::DealtTo(Objects::Those) => {
                let clause = self.redirected_damage_to(*matching, "that creature");
                let prefix = self.duration_prefix(duration);
                return format!("{prefix}{clause}");
            }
            _ => return self.redirected_next(*matching, rewrite, duration),
        };
        if let Some(clause) = this_turn::each_time(self, matching, dealt, duration) {
            return clause;
        }
        // "Choose target creature. Until your next turn, if that creature would deal ...": a
        // lasting change of one target's damage names the target first, before the clause
        // mentions it and leaves it "it".
        let named = match matching.source {
            Filter::OneOf(one @ &Objects::Target(_)) if duration == Duration::UntilYourNextTurn => {
                Some(self.objects(*one))
            }
            _ => None,
        };
        let clause = self.replaced_damage(*matching, dealt);
        // "If a creature would deal combat damage to a creature this turn, it deals double that damage
        // to that creature instead."
        if let (Some(Recipients::Permanents(Objects::All { filter, .. })), Duration::EndOfTurn) =
            (matching.to, duration)
        {
            let whom = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            return this_turn::said(&clause, rewrite).replacen(
                " instead",
                &format!(" to that {whom} instead"),
                1,
            );
        }
        if (matching.to.is_none()
            || matching.players_and_kind().is_some()
            || matches!(
                matching.to,
                Some(
                    Recipients::Players(Players::EachOpponent)
                        | Recipients::Both(Players::EachOpponent, _)
                )
            ))
            && duration == Duration::EndOfTurn
        {
            // "Would deal damage this turn to an opponent or a permanent an opponent controls".
            if matches!(matching.to, Some(Recipients::Both(..)))
                && matching.players_and_kind().is_none()
            {
                return clause.replacen(" damage to ", " damage this turn to ", 1);
            }
            return this_turn::said(&clause, rewrite);
        }
        let prefix = self.duration_prefix(duration);
        if let Some(target) = named {
            let that = format!("that {}", target.trim_start_matches("target "));
            // The clause names it in full, or "it" once the sentence before has.
            let clause = clause
                .replacen(&format!("a source among {target}"), &that, 1)
                .replacen("a source among it", &that, 1);
            return format!("choose {target}. {prefix}{clause}");
        }
        format!("{prefix}{clause}")
    }
}

/// Whether `filter` asks for creatures, whose damage a card says without "sources".
pub(in crate::render) fn asks_for_creatures(filter: Filter) -> bool {
    let creatures = Filter::Types(Types::CREATURE);
    // "By creatures with first strike": creatures and no other type.
    filter == creatures
        || matches!(filter, Filter::All(each) if each.contains(&creatures))
}

/// "Damage", "combat damage" or "noncombat damage", as [`DamageMatch::combat`] says.
pub(in crate::render) fn damage_kind(combat: Option<bool>) -> &'static str {
    match combat {
        None => "damage",
        Some(true) => "combat damage",
        Some(false) => "noncombat damage",
    }
}

/// What a replacement of damage has a source deal instead.
#[derive(Clone, Copy)]
pub(in crate::render) enum Dealt {
    /// "That much damage plus N."
    Plus(u8),
    PlusAmount(Amount),
    /// "That much damage minus N."
    Less(u8),
    /// "Damage equal to" the amount, of damage that would be less.
    AtLeast(Amount),
    /// "N damage", of any damage that would be dealt.
    Exactly(u8),
    /// "Double (triple, N times) that damage."
    Times(u8),
    /// "Half that damage, rounded down."
    Half,
    /// "Prevent N of that damage."
    Prevented(u8),
    /// "Prevent X of that damage, where X is" the amount, after "you may " or nothing.
    PreventedX(&'static str, Amount),
    /// "Prevent all but N of that damage."
    AllButPrevented(u8),
}

impl Ctx {
    /// The clause of a replacement that changes how much damage is dealt
    /// ([`crate::Replaced::Damage`]): "if a source would deal damage to a permanent or player,
    /// it deals double that damage to that permanent or player instead" (Furnace of Rath), "if
    /// a red source you control would deal damage to an opponent or a permanent an opponent
    /// controls, it deals that much damage plus 2 instead" (Torbran, Thane of Red Fell).
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per way of saying the damage"
    )]
    pub(in crate::render) fn replaced_damage(
        &mut self,
        matching: DamageMatch,
        dealt: Dealt,
    ) -> String {
        if matching == DamageMatch::BETWEEN_CHOSEN_PLAYERS
            && let Dealt::Times(n) = dealt
        {
            let many = if n == 2 {
                "double".to_owned()
            } else {
                format!("{} times", number(n))
            };
            return format!(
                "if a source controlled by one of the chosen players would deal damage to the \
                 other chosen player or a permanent that player controls, that source deals {many} \
                 that damage to that player or permanent instead"
            );
        }
        let source = if matching.source == Filter::Any {
            "a source".to_owned()
        } else if let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            self.one_damaged(*one)
        } else {
            // "A creature you control", not "a creature source you control".
            // "A red spell", of a source that must be on the stack.
            let kind = if zone_of(matching.source) == Some(crate::Zone::Stack) {
                Kind::Spell
            } else {
                Kind::Source
            };
            self.noun(matching.source, kind)
                .indefinite(kind)
                .replace(" creature source", " creature")
        };
        let source = another(matching.source, source);
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        // "If equipped creature would deal combat damage, it deals double that damage instead":
        // of the host's damage, whatever it is dealt to goes unsaid.
        let hosts_own =
            matching.to.is_none() && matching.source == Filter::OneOf(&Objects::AttachedTo);
        let host = Recipients::Permanents(Objects::AttachedTo);
        let that = match matching.to {
            None if hosts_own => "",
            // "It deals that much damage minus 1 to that creature instead."
            Some(Recipients::Permanents(_))
                if matches!(dealt, Dealt::Less(_)) && to.starts_with("a creature") =>
            {
                " to that creature"
            }
            Some(to) if to == host && matching.source != Filter::Any => {
                &format!(" to {}", self.attached_to())
            }
            None => " to that permanent or player",
            Some(Recipients::Players(Players::EachPlayer | Players::Enchanted)) => {
                " to that player"
            }
            Some(Recipients::Players(Players::EachOpponent))
                if matches!(dealt, Dealt::Times(_)) =>
            {
                " to that player"
            }
            Some(_) => "",
        };
        // "If a red source you control would deal an amount of noncombat damage less than Ojer
        // Axonil's power to an opponent, that source deals damage equal to Ojer Axonil's power
        // instead."
        if let Dealt::AtLeast(amount) = dealt {
            let least = self.amount(amount);
            return format!(
                "if {source} would deal an amount of {damage} less than {least} to {to}, that \
                 source deals damage equal to {least} instead"
            );
        }
        let dealt = match dealt {
            Dealt::Exactly(n) => {
                let source = source.replacen("a source", "any source", 1);
                return format!(
                    "if {source} would deal 1 or more {damage} to {to}, it deals {n} damage{that} instead"
                );
            }
            Dealt::Prevented(n) => {
                return format!(
                    "if {source} would deal {damage} to {to}, prevent {n} of that damage"
                );
            }
            Dealt::PreventedX(may, amount) => {
                let x = self.where_x_is(amount);
                return format!(
                    "if {source} would deal {damage} to {to}, {may}prevent X of that damage{x}"
                );
            }
            Dealt::AllButPrevented(n) => {
                let to = self.another(matching).unwrap_or(to);
                return format!(
                    "if {source} would deal {damage} to {to}, prevent all but {n} of that damage"
                );
            }
            // Said above.
            Dealt::AtLeast(_) => String::new(),
            Dealt::PlusAmount(Amount::X) => "that much damage plus X".to_owned(),
            Dealt::PlusAmount(amount) => format!(
                "that much damage plus an amount of damage equal to {}",
                self.amount(amount)
            ),
            Dealt::Plus(n) => format!("that much damage plus {n}"),
            Dealt::Less(n) => format!("that much damage minus {n}"),
            Dealt::Half => "half that damage, rounded down,".to_owned(),
            Dealt::Times(2) => "double that damage".to_owned(),
            Dealt::Times(3) => "triple that damage".to_owned(),
            Dealt::Times(n) => format!("{} times that damage", number(n)),
        };
        let to = if hosts_own {
            String::new()
        } else {
            format!(" to {to}")
        };
        format!("if {source} would deal {damage}{to}, it deals {dealt}{that} instead")
    }
}
