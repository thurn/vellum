//! The engine's enums mirrored under the protocol's wire names.

use serde::{Deserialize, Serialize};
use vellum_card::{
    CounterKind, DecisionKind, Keywords, ManaColor, TurnStep, Types, Zone, counter_kinds,
};
use vellum_kernel::decision::StallReason;
use vellum_kernel::event::Reason;
use vellum_kernel::state::MulliganStatus;

/// The engine's enums, mirrored so the protocol owns its wire names.
macro_rules! mirror {
    ($(#[$meta:meta])* $name:ident from $engine:ty { $($variant:ident),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name {
            $($variant),*
        }

        impl From<$engine> for $name {
            fn from(v: $engine) -> Self {
                match v {
                    $(<$engine>::$variant => $name::$variant),*
                }
            }
        }

        impl From<$name> for $engine {
            fn from(v: $name) -> Self {
                match v {
                    $($name::$variant => <$engine>::$variant),*
                }
            }
        }
    };
}

mirror! {
    /// What is being decided ([`DecisionKind`]).
    Kind from DecisionKind {
        Priority, PlayOrDraw, KeepOrMulligan, TriggerOrder, Attacker, AttackTarget, Blocker,
        BlockTarget, DamageDivision, X, TargetCount, Target, PaymentPlan, ManaPayment, CastOffer,
        YesNo, ChooseObject, ChooseUpTo, Mode,
    }
}

mirror! {
    /// A step of the turn ([`TurnStep`]).
    Step from TurnStep {
        Untap, Upkeep, Draw, PrecombatMain, BeginningOfCombat, DeclareAttackers,
        DeclareBlockers, FirstStrikeDamage, CombatDamage, EndOfCombat, PostcombatMain, End,
        Cleanup,
    }
}

mirror! {
    /// A player's mulligan declaration this round ([`MulliganStatus`]).
    Declaration from MulliganStatus {
        Undeclared, WillMulligan, Kept, WillFreeMulligan, WillAct, UndeclaredBottomed,
    }
}

/// A zone on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZoneName {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    Nowhere,
    Sideboard,
    /// Part of a merged permanent, under or over the card in the permanent's own slot
    /// ([CR 731.2](https://yawgatog.com/resources/magic-rules/#R7312)).
    Merged,
    /// The command zone of a Commander game, where each commander starts
    /// ([CR 903.6](https://yawgatog.com/resources/magic-rules/#R9036)).
    Command,
    /// The ante zone, which every player's anted cards share
    /// ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)).
    Ante,
    /// A player's face-up pile of Attractions in the command zone, apart from their Attraction deck
    /// ([CR 718.6a](https://yawgatog.com/resources/magic-rules/#R7186a)): "The pile is not its own
    /// zone", but a table shows it as a pile of its own.
    Junkyard,
    /// A player's face-down Attraction deck in the command zone
    /// ([CR 718.2](https://yawgatog.com/resources/magic-rules/#R7182)). Nobody sees its cards, so
    /// no object of a view lies there: a card only ever comes from it
    /// ([`PlayerState::attraction_deck`](crate::protocol::PlayerState::attraction_deck)).
    AttractionDeck,
}

impl From<Zone> for ZoneName {
    fn from(zone: Zone) -> Self {
        match zone {
            Zone::Library => Self::Library,
            Zone::Hand => Self::Hand,
            Zone::Battlefield => Self::Battlefield,
            Zone::Graveyard => Self::Graveyard,
            Zone::Exile => Self::Exile,
            Zone::Stack => Self::Stack,
            Zone::Nowhere => Self::Nowhere,
            Zone::Merged => Self::Merged,
            Zone::Command => Self::Command,
            Zone::Ante => Self::Ante,
            Zone::Outside => Self::Sideboard,
        }
    }
}

impl TryFrom<ZoneName> for Zone {
    type Error = &'static str;

    fn try_from(zone: ZoneName) -> Result<Self, Self::Error> {
        Ok(match zone {
            ZoneName::Library => Self::Library,
            ZoneName::Hand => Self::Hand,
            ZoneName::Battlefield => Self::Battlefield,
            ZoneName::Graveyard => Self::Graveyard,
            ZoneName::Exile => Self::Exile,
            ZoneName::Stack => Self::Stack,
            ZoneName::Nowhere => Self::Nowhere,
            ZoneName::Merged => Self::Merged,
            ZoneName::Command | ZoneName::Junkyard | ZoneName::AttractionDeck => Self::Command,
            ZoneName::Ante => Self::Ante,
            ZoneName::Sideboard => return Err("the engine has no sideboard zone"),
        })
    }
}

mirror! {
    /// Why an object changed zones ([`Reason`]).
    Why from Reason {
        Play, Draw, Discard, RandomDiscard, Destroy, Sacrifice, StateBased, Exile, Created, Return, Effect,
        Cast, Counter, Resolve, Mill, Companion, HiddenPick, Airbent, Discover,
    }
}

/// Mirrors the kinds of counter from their one list (`vellum_card::counter_kinds`).
macro_rules! counters {
    ($($(#[$doc:meta])* $variant:ident = $name:literal),* $(,)?) => {
        mirror! {
            /// A kind of counter ([`CounterKind`]).
            Counter from CounterKind { $($variant),* }
        }
    };
}

counter_kinds!(counters);

impl Counter {
    /// A counter removal choice numbers the kinds in the order of the card vocabulary.
    pub fn from_index(index: u64) -> Option<Self> {
        CounterKind::ALL
            .get(usize::try_from(index).ok()?)
            .copied()
            .map(Self::from)
    }

    /// The protocol kind for a counter with this printed name.
    pub fn named(name: &str) -> Option<Self> {
        CounterKind::named(name).map(Self::from)
    }

    /// Its name in the rules, as in `"burden"` or `"+1/+1"`.
    pub fn name(self) -> &'static str {
        CounterKind::from(self).name()
    }

    /// The count and kind in Arena's inspector wording: `"1 Burden Counter"`, `"2 Burden Counters"`.
    pub fn count_label(self, count: i64) -> String {
        let name = match self.name() {
            "+1/+1" => "+1/+1".to_owned(),
            "-1/-1" => "\u{2212}1/\u{2212}1".to_owned(),
            other => title_case_words(other),
        };
        let noun = if count == 1 { "Counter" } else { "Counters" };
        format!("{count} {name} {noun}")
    }
}

fn title_case_words(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (index, word) in text.split(' ').enumerate() {
        if index > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            for upper in first.to_uppercase() {
                out.push(upper);
            }
            out.push_str(chars.as_str());
        }
    }
    out
}

mirror! {
    /// Why the engine gave up on a game ([`StallReason`]).
    Stall from StallReason { DecisionsPerTurn, Turns, StateBasedIterations, Capacity }
}

mirror! {
    /// A type of mana ([`ManaColor`]).
    Mana from ManaColor { White, Blue, Black, Red, Green, Colorless }
}

/// A card type (CR 300.1), those the implemented cards use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CardType {
    Artifact,
    /// A battle, which the table lays on its protector's side ([`ObjectView::table_side`]).
    Battle,
    Creature,
    Enchantment,
    Instant,
    Land,
    Planeswalker,
    Sorcery,
}

/// A keyword ability a permanent can show (CR 702), those implemented permanents
/// use in combat, and phasing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Keyword {
    FirstStrike,
    Flying,
    Reach,
    Vigilance,
    Shadow,
    Defender,
    Fear,
    Intimidate,
    Skulk,
    Horsemanship,
    Flanking,
    Phasing,
}

impl Keyword {
    pub const ALL: [(Keywords, Keyword); 12] = [
        (Keywords::FIRST_STRIKE, Keyword::FirstStrike),
        (Keywords::FLYING, Keyword::Flying),
        (Keywords::REACH, Keyword::Reach),
        (Keywords::VIGILANCE, Keyword::Vigilance),
        (Keywords::SHADOW, Keyword::Shadow),
        (Keywords::DEFENDER, Keyword::Defender),
        (Keywords::FEAR, Keyword::Fear),
        (Keywords::INTIMIDATE, Keyword::Intimidate),
        (Keywords::SKULK, Keyword::Skulk),
        (Keywords::HORSEMANSHIP, Keyword::Horsemanship),
        (Keywords::FLANKING, Keyword::Flanking),
        (Keywords::PHASING, Keyword::Phasing),
    ];
}

impl CardType {
    pub const ALL: [(Types, CardType); 8] = [
        (Types::ARTIFACT, CardType::Artifact),
        (Types::BATTLE, CardType::Battle),
        (Types::CREATURE, CardType::Creature),
        (Types::ENCHANTMENT, CardType::Enchantment),
        (Types::INSTANT, CardType::Instant),
        (Types::LAND, CardType::Land),
        (Types::PLANESWALKER, CardType::Planeswalker),
        (Types::SORCERY, CardType::Sorcery),
    ];
}

/// A counter with a rules-defined name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedCounter<N = i32> {
    pub name: String,
    pub count: N,
}

/// A zone belonging to a player, relative to the viewer. In a shared-deck game a library or
/// graveyard `side` names the player who acts (who shuffles, looks or scries), and the zone is
/// the shared one ([`PlayerView::shared`](crate::protocol::PlayerView::shared)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneRef {
    pub side: super::Side,
    pub zone: ZoneName,
}

/// A battlefield row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RowName {
    Creatures,
    Others,
    Lands,
}

#[cfg(test)]
mod tests {
    use super::Counter;

    #[test]
    fn counter_count_label_uses_arena_singular_and_plural_names() {
        assert_eq!(Counter::Burden.count_label(1), "1 Burden Counter");
        assert_eq!(Counter::Burden.count_label(2), "2 Burden Counters");
        assert_eq!(Counter::Charge.count_label(2), "2 Charge Counters");
        assert_eq!(
            Counter::FirstStrike.count_label(1),
            "1 First Strike Counter"
        );
        assert_eq!(Counter::PlusOne.count_label(1), "1 +1/+1 Counter");
        assert_eq!(
            Counter::PlusOne.count_label(3_000_000_000),
            "3000000000 +1/+1 Counters"
        );
        assert_eq!(
            Counter::MinusOne.count_label(2),
            "2 \u{2212}1/\u{2212}1 Counters"
        );
    }
}
