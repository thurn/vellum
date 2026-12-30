//! The keyword lines of devour, amplify, tribute, exploit and fabricate, with Oracle's
//! reminder text, and devour's, amplify's and tribute's rules as clauses where no keyword line
//! says them.

use super::{Ability, Behavior, Ctx, Effect, Filter, TriggerEvent};
use crate::ability::{EntryKeyword, devour_of, devours_that_many, entry_choice_of};
use crate::continuous::{EntryAction, Replacement, Rewrite};
use crate::cost::CostPart;
use crate::effect::KeywordEffect;
use crate::render::filters::Kind;
use crate::render::words::{counted, number, with_article};

impl Ctx {
    /// The keyword line of devour, exploit or fabricate, or `None` for any other ability.
    #[allow(
        clippy::too_many_lines,
        reason = "exhaustive match over entry keyword effects"
    )]
    pub(super) fn entry_keyword_line(
        &mut self,
        ability: &Ability,
        reminder: bool,
    ) -> Option<String> {
        if let Some((per, filter)) = ability.replacement().and_then(devour_of) {
            return Some(self.devour_line(per, filter, reminder));
        }
        if let Some(filter) = ability.replacement().and_then(devours_that_many) {
            return Some(self.devour_that_many_line(filter, reminder));
        }
        if let Some((keyword, n)) = ability.replacement().and_then(entry_choice_of) {
            return Some(self.entry_choice_line(keyword, n, reminder));
        }
        if let Some(line) = ability
            .replacement()
            .and_then(|replacement| choice_keyword_line(replacement, reminder))
        {
            return Some(line);
        }
        if let Some(line) = self.backup_line(ability, reminder) {
            return Some(line);
        }
        let enters = ability
            .trigger()
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Enters));
        let Behavior::Data(effect) = ability.body() else {
            return None;
        };
        if !enters || ability.condition().is_some() {
            return None;
        }
        let Effect::Keyword(keyword) = *effect else {
            return None;
        };
        match *keyword {
            KeywordEffect::Exploit => Some(if reminder {
                "Exploit (When this creature enters, you may sacrifice a creature.)".to_owned()
            } else {
                "Exploit".to_owned()
            }),
            KeywordEffect::Fabricate { count, .. } => Some(if reminder {
                format!(
                    "Fabricate {count} (When this creature enters, {}.)",
                    fabricate_choice(count)
                )
            } else {
                format!("Fabricate {count}")
            }),
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::ExileFaceDown(_)
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::ExileFaceDownLinked(_)
            | KeywordEffect::ExileFaceDownSeenBy { .. }
            | KeywordEffect::ExileFaceDownLinkedSeenBy { .. }
            | KeywordEffect::CloakShuffled(_)
            | KeywordEffect::CloakShuffledTapped(_)
            | KeywordEffect::ManifestShuffled(_)
            | KeywordEffect::Detain(_)
            | KeywordEffect::TurnFaceDownAs(..)
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::ReturnFaceDown(_)
            | KeywordEffect::ReturnFaceDownUnder(..)
            | KeywordEffect::ReturnFaceDownTappedAs(..)
            | KeywordEffect::PutFaceDownWithNotedName { .. }
            | KeywordEffect::ReturnFaceDownLand { .. }
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::BecomeRenowned(_)
            | KeywordEffect::Suspect(_)
            | KeywordEffect::Unsuspect(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::Ungoad(_)
            | KeywordEffect::GoadNamedHere
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. }
            | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::ExchangeBlockers(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::AuraSwap
            | KeywordEffect::Haunt
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::NextSpellCantBeCountered(_)
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellReduction(_)
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::NextSpellCascade(_)
            | KeywordEffect::NextCascadeFor(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::BecomeSaddled(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
        }
    }

    /// "Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters
    /// with twice that many +1/+1 counters on it.)", or "Devour artifact 1" with the quality.
    fn devour_line(&mut self, per: u8, filter: &Filter, reminder: bool) -> String {
        let (quality, those) = self.devoured_nouns(filter);
        let keyword = match quality {
            Some(quality) => format!("Devour {quality} {per}"),
            None => format!("Devour {per}"),
        };
        if !reminder {
            return keyword;
        }
        format!(
            "{keyword} (As this creature enters, you may sacrifice any number of {those}. It \
             enters with {} +1/+1 counters on it.)",
            times_that_many(per)
        )
    }

    /// "Devour X, where X is the number of creatures devoured this way (As this creature enters, you
    /// may sacrifice any number of creatures. It enters with X +1/+1 counters on it for each of
    /// those creatures.)"
    fn devour_that_many_line(&mut self, filter: &Filter, reminder: bool) -> String {
        let (quality, those) = self.devoured_nouns(filter);
        let quality = quality.map_or_else(String::new, |quality| format!("{quality} "));
        let keyword =
            format!("Devour {quality}X, where X is the number of {those} devoured this way");
        if !reminder {
            return keyword;
        }
        format!(
            "{keyword} (As this creature enters, you may sacrifice any number of {those}. It enters \
             with X +1/+1 counters on it for each of those {those}.)"
        )
    }

    /// Devour's rule as clauses, for a replacement no keyword line says.
    pub(in crate::render) fn devour_clauses(
        &mut self,
        this: &str,
        per: u8,
        filter: &Filter,
    ) -> Vec<String> {
        let (_, those) = self.devoured_nouns(filter);
        vec![
            format!("as {this} enters, you may sacrifice any number of {those}"),
            format!(
                "it enters with {} +1/+1 counters on it",
                times_that_many(per)
            ),
        ]
    }

    /// "Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Bird and/or
    /// Soldier card you reveal in your hand.)" or "Tribute 3 (As this creature enters, an
    /// opponent of your choice may put three +1/+1 counters on it.)", as Oracle words them.
    fn entry_choice_line(&mut self, keyword: EntryKeyword, n: u8, reminder: bool) -> String {
        let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
        let (name, text) = match keyword {
            EntryKeyword::Amplify => (
                "Amplify",
                format!(
                    "As this creature enters, put {counters} on it for each {} card you reveal in \
                     your hand.",
                    self.own_creature_types()
                ),
            ),
            EntryKeyword::Tribute => (
                "Tribute",
                format!(
                    "As this creature enters, an opponent of your choice may put {counters} on \
                     it."
                ),
            ),
        };
        if reminder {
            format!("{name} {n} ({text})")
        } else {
            format!("{name} {n}")
        }
    }

    /// What a permanent does with each object it chooses as it enters ([`Rewrite::ForEach`]).
    pub(in crate::render) fn for_each_as_it_enters(
        &mut self,
        this: &str,
        action: EntryAction,
        per: u8,
        filter: &'static Filter,
    ) -> Vec<String> {
        match action {
            EntryAction::Sacrifice => self.devour_clauses(this, per, filter),
            EntryAction::SacrificeForThatMany => {
                let (_, those) = self.devoured_nouns(filter);
                let counters = times_that_many(per);
                vec![
                    format!("as {this} enters, you may sacrifice any number of {those}"),
                    format!(
                        "it enters with {counters} +1/+1 counters on it for each of those {those}"
                    ),
                ]
            }
            EntryAction::SacrificeForSize => {
                let (_, those) = self.devoured_nouns(filter);
                vec![
                    format!("as {this} enters, sacrifice any number of {those}"),
                    format!(
                        "{this}'s power becomes the total power of those {those} and its \
                         toughness becomes their total toughness"
                    ),
                ]
            }
            EntryAction::RemoveEveryCounter => {
                let those = self.noun(*filter, Kind::Permanent).plural(Kind::Permanent);
                let counters = counted(per, "+1/+1 counter", "+1/+1 counters");
                vec![
                    format!("as {this} enters, remove all counters from all {those}"),
                    format!(
                        "{this} enters with {counters} on it for each counter removed this way"
                    ),
                ]
            }
            EntryAction::RevealFromHand => self.reveal_from_hand_clauses(this, per, filter),
            EntryAction::ExileFromGraveyard
            | EntryAction::ExileOneFromAnyGraveyard
            | EntryAction::ExileOneFromYourGraveyard
            | EntryAction::ExileAnyFromYourGraveyard => {
                self.exiled_as_it_enters(this, action, per, *filter)
            }
            EntryAction::ReturnToHand => self.returns_as_it_enters(this, per, *filter),
            EntryAction::RemoveAllCounters => self.removes_counters_as_it_enters(this, per, filter),
            EntryAction::DiscardForCounters(kinds) => {
                self.discards_as_it_enters(this, *filter, kinds)
            }
            EntryAction::Process(n) => processes_as_it_enters(this, n, per),
        }
    }

    /// Amplify's rule, or "As this enters, you may reveal any number of other [cards `filter`
    /// accepts] from your hand. This enters with N +1/+1 counters on it for each card revealed
    /// this way." ([`crate::EntryAction::RevealFromHand`]).
    pub(in crate::render) fn reveal_from_hand_clauses(
        &mut self,
        this: &str,
        per: u8,
        filter: &'static Filter,
    ) -> Vec<String> {
        let replacement = crate::continuous::Replacement::reveal_as_enters(per, filter);
        if let Some((keyword, n)) = crate::ability::entry_choice_of(&replacement) {
            return self.entry_choice_clauses(this, keyword, n);
        }
        let kind = crate::render::filters::Kind::Card(None);
        let those = self.noun(*filter, kind).plural(kind);
        let counters = counted(per, "+1/+1 counter", "+1/+1 counters");
        vec![
            format!("as {this} enters, you may reveal any number of other {those} from your hand"),
            format!("{this} enters with {counters} on it for each card revealed this way"),
        ]
    }

    /// Amplify's or tribute's rule as clauses, for a replacement no keyword line says.
    pub(in crate::render) fn entry_choice_clauses(
        &mut self,
        this: &str,
        keyword: EntryKeyword,
        n: u8,
    ) -> Vec<String> {
        let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
        match keyword {
            EntryKeyword::Amplify => vec![format!(
                "as {this} enters, put {counters} on it for each {} card you reveal in your hand",
                self.own_creature_types()
            )],
            EntryKeyword::Tribute => vec![format!(
                "as {this} enters, an opponent of your choice may put {counters} on it"
            )],
        }
    }

    /// The creature types the face prints, "Bird and/or Soldier", which amplify's reminder
    /// names for "cards that share a creature type with it".
    fn own_creature_types(&self) -> String {
        let names: Vec<String> = self.face.map_or_default(|face| {
            face.subtypes
                .read(&crate::Words::NONE)
                .iter()
                .filter(|subtype| subtype.card_type().intersects(crate::Types::CREATURE))
                .map(|subtype| subtype.name().to_owned())
                .collect()
        });
        crate::render::words::list(&names, "and/or")
    }

    /// "As this enters, exile up to X creature cards from your graveyard. It enters with three
    /// +1/+1 counters on it for each creature card exiled this way"
    /// ([`crate::EntryAction::ExileFromGraveyard`]), "As this Vehicle enters, exile a creature card
    /// from a graveyard" ([`crate::EntryAction::ExileOneFromAnyGraveyard`]), or "an instant or
    /// sorcery card from your graveyard" ([`crate::EntryAction::ExileOneFromYourGraveyard`]).
    pub(in crate::render) fn exiled_as_it_enters(
        &mut self,
        this: &str,
        action: crate::EntryAction,
        per: u8,
        filter: Filter,
    ) -> Vec<String> {
        let kind = Kind::Card(Some(crate::Zone::Graveyard));
        let noun = self.noun(filter, kind);
        if action == crate::EntryAction::ExileAnyFromYourGraveyard {
            let several = noun.plural(kind);
            return vec![format!(
                "as {this} enters, exile any number of {several} from your graveyard"
            )];
        }
        if action != crate::EntryAction::ExileFromGraveyard {
            let one = noun.indefinite(kind);
            let whose = if action == crate::EntryAction::ExileOneFromAnyGraveyard {
                "a"
            } else {
                "your"
            };
            return vec![format!(
                "as {this} enters, exile {one} from {whose} graveyard"
            )];
        }
        let (one, several) = (noun.singular(kind), noun.plural(kind));
        let counters = counted(per, "+1/+1 counter", "+1/+1 counters");
        vec![
            format!("as {this} enters, exile up to X {several} from your graveyard"),
            format!("it enters with {counters} on it for each {one} exiled this way"),
        ]
    }

    /// "As this creature enters, you may return a nonland permanent you control to its owner's
    /// hand" ([`crate::EntryAction::ReturnToHand`]).
    pub(in crate::render) fn returns_as_it_enters(
        &mut self,
        this: &str,
        per: u8,
        filter: Filter,
    ) -> Vec<String> {
        let kind = Kind::Permanent;
        let one = self.noun(filter, kind).indefinite(kind);
        let counters = counted(per, "+1/+1 counter", "+1/+1 counters");
        vec![
            format!("as {this} enters, you may return {one} you control to its owner's hand"),
            format!("if you do, {this} enters with {counters} on it"),
        ]
    }

    /// "As this creature enters, remove all counters from any number of artifacts, creatures, and
    /// enchantments. It enters with X +1/+1 counters on it, where X is twice the number of counters
    /// removed this way" ([`crate::EntryAction::RemoveAllCounters`]).
    pub(in crate::render) fn removes_counters_as_it_enters(
        &mut self,
        this: &str,
        per: u8,
        filter: &Filter,
    ) -> Vec<String> {
        let those = self.uncountered_nouns(*filter);
        let times = match per {
            1 => String::new(),
            2 => "twice ".to_owned(),
            n => format!("{} times ", crate::render::words::number(n)),
        };
        vec![
            format!("as {this} enters, remove all counters from any number of {those}"),
            format!(
                "{this} enters with X +1/+1 counters on it, where X is {times}the number of \
                 counters removed this way"
            ),
        ]
    }

    /// "As this creature enters, discard any number of creature cards. It enters with a flying counter
    /// on it if a card discarded this way has flying. The same is true for first strike and
    /// vigilance" ([`crate::EntryAction::DiscardForCounters`]).
    pub(in crate::render) fn discards_as_it_enters(
        &mut self,
        this: &str,
        filter: Filter,
        kinds: &[crate::CounterKind],
    ) -> Vec<String> {
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        let names: Vec<String> = kinds.iter().map(|kind| kind.name().to_owned()).collect();
        let mut clauses = vec![format!("as {this} enters, discard any number of {cards}")];
        if let Some((first, rest)) = names.split_first() {
            let counter = with_article(&format!("{first} counter"));
            clauses.push(format!(
                "it enters with {counter} on it if a card discarded this way has {first}"
            ));
            if !rest.is_empty() {
                clauses.push(format!(
                    "the same is true for {}",
                    crate::render::words::list(rest, "and")
                ));
            }
        }
        clauses
    }

    /// The permanents any number of which lose their counters: each may be of any of the types, so
    /// Oracle text joins those with "and".
    fn uncountered_nouns(&mut self, filter: Filter) -> String {
        let either = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        either.replacen(" or ", " and ", 1)
    }

    fn devoured_nouns(&mut self, filter: &Filter) -> (Option<String>, String) {
        let noun = self.noun(*filter, Kind::Permanent);
        let creatures = matches!(filter, Filter::Types(crate::Types::CREATURE));
        let quality = (!creatures).then(|| noun.singular(Kind::Permanent));
        (quality, noun.plural(Kind::Permanent))
    }
}

/// The permanents that `face` acts on as it enters, in the plural for its prompt. These are those
/// whose counters it removes ([`crate::EntryAction::RemoveAllCounters`]), "artifacts, creatures,
/// and enchantments", or those it devours ([`crate::Replacement::devour`]), "Foods". `None` for
/// any other face, and for devour of creatures or artifacts, whose prompt a card type's count
/// names.
pub fn render_entry_nouns(face: &crate::Face) -> Option<String> {
    let (action, filter) = face.abilities.iter().find_map(|ability| {
        if let Rewrite::ForEach {
            action:
                action @ (crate::EntryAction::RemoveAllCounters
                | crate::EntryAction::Sacrifice
                | crate::EntryAction::SacrificeForThatMany
                | crate::EntryAction::SacrificeForSize),
            filter,
            ..
        } = ability.replacement()?.rewrite
        {
            Some((action, *filter))
        } else {
            None
        }
    })?;
    let mut ctx = Ctx::bare(crate::ability::AbilityKind::Replacement);
    if let crate::EntryAction::RemoveAllCounters = action {
        return Some(ctx.uncountered_nouns(filter));
    }
    (!matches!(
        filter,
        Filter::Types(crate::Types::CREATURE | crate::Types::ARTIFACT)
    ))
    .then(|| ctx.devoured_nouns(&filter).1)
}

/// The cards of which `face` discards any number as it enters
/// ([`crate::EntryAction::DiscardForCounters`]), in the plural for its prompt: "creature cards".
/// `None` for a face that discards none so.
pub fn render_discarded_as_enters(face: &crate::Face) -> Option<String> {
    let filter = face.abilities.iter().find_map(|ability| {
        if let Rewrite::ForEach {
            action: crate::EntryAction::DiscardForCounters(_),
            filter,
            ..
        } = ability.replacement()?.rewrite
        {
            Some(*filter)
        } else {
            None
        }
    })?;
    let mut ctx = Ctx::bare(crate::ability::AbilityKind::Replacement);
    let kind = Kind::Card(None);
    Some(ctx.noun(filter, kind).plural(kind))
}

/// The keyword line of riot, unleash or ravenous, recognized by the address of the keyword's
/// replacement, with Oracle's reminder text.
fn choice_keyword_line(replacement: &Replacement, reminder: bool) -> Option<String> {
    let (keyword, text) = if core::ptr::eq(replacement, &raw const crate::ability::RIOT) {
        (
            "Riot",
            "This creature enters with your choice of a +1/+1 counter or haste.",
        )
    } else if core::ptr::eq(replacement, &raw const crate::ability::UNLEASH) {
        (
            "Unleash",
            "You may have this creature enter with a +1/+1 counter on it. It can't block as long \
             as it has a +1/+1 counter on it.",
        )
    } else if core::ptr::eq(replacement, &raw const crate::ability::RAVENOUS_COUNTERS) {
        (
            "Ravenous",
            "This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card \
             when it enters.",
        )
    } else {
        return None;
    };
    Some(if reminder {
        format!("{keyword} ({text})")
    } else {
        keyword.to_owned()
    })
}

/// "As this creature enters, you may put two cards your opponents own from exile into their owners'
/// graveyards. If you do, this creature enters with four +1/+1 counters on it"
/// ([`crate::EntryAction::Process`]).
fn processes_as_it_enters(this: &str, n: u8, counters: u8) -> Vec<String> {
    let cards = crate::render::costs::processed(n);
    let counters = counted(counters, "+1/+1 counter", "+1/+1 counters");
    vec![
        format!("as {this} enters, you may put {cards}"),
        format!("if you do, {this} enters with {counters} on it"),
    ]
}

/// Riot's or unleash's rule as clauses, for a replacement no keyword line says: "you may
/// have this creature enter with an additional +1/+1 counter on it", and "if you don't, it
/// gains haste" for keywords given otherwise.
pub(in crate::render) fn may_add_counter_clauses(
    this: &str,
    kind: crate::CounterKind,
    otherwise: crate::Keywords,
) -> Vec<String> {
    let mut clauses = vec![format!(
        "you may have {this} enter with an additional {} counter on it",
        kind.name()
    )];
    if !otherwise.is_empty() {
        let gains = crate::render::words::list(&crate::render::words::keywords(otherwise), "and");
        clauses.push(format!("if you don't, it gains {}", gains.to_lowercase()));
    }
    clauses
}

/// "that many", "twice that many", "three times that many".
fn times_that_many(per: u8) -> String {
    match per {
        1 => "that many".to_owned(),
        2 => "twice that many".to_owned(),
        n => format!("{} times that many", number(n)),
    }
}

/// Fabricate's choice as its reminder text words it, "put a +1/+1 counter on it or create a
/// 1/1 colorless Servo artifact creature token", with the number spelled out above one.
pub(in crate::render) fn fabricate_choice(count: u8) -> String {
    let counters = counted(count, "+1/+1 counter", "+1/+1 counters");
    let servos = counted(
        count,
        "1/1 colorless Servo artifact creature token",
        "1/1 colorless Servo artifact creature tokens",
    );
    format!("put {counters} on it or create {servos}")
}

/// Whether `trigger` is this object entering or attacking, which Oracle text says as one:
/// "Whenever this creature enters or attacks".
pub(super) fn enters_or_attacks(trigger: &crate::Trigger) -> bool {
    let mut events = trigger.events();
    let plain = |found: Option<&crate::Trigger>, wanted: crate::Trigger| {
        found.is_some_and(|found| {
            found.event == wanted.event
                && found.whose == wanted.whose
                && matches!(found.subject, crate::Subject::This)
        })
    };
    plain(events.next(), crate::Trigger::ENTERS)
        && plain(events.next(), crate::Trigger::ATTACKS)
        && events.next().is_none()
}

/// Whether `cost` names the source object, so its effect refers to it as "it".
/// Whether the cost removes one counter from the object.
pub(super) fn cost_removes_one_counter(cost: &crate::cost::Cost) -> bool {
    cost.parts().iter().any(|part| {
        matches!(
            part,
            CostPart::This(crate::cost::CostAction::RemoveCounter(_))
        )
    })
}

pub(super) fn cost_names_this(cost: &crate::cost::Cost) -> bool {
    cost.parts().iter().any(|part| {
        matches!(
            part,
            CostPart::This(
                crate::cost::CostAction::Sacrifice
                    | crate::cost::CostAction::Discard
                    | crate::cost::CostAction::RemoveCounters(..)
            )
        )
    })
}
