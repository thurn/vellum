//! The index of the Effects store by kind of payload.
//!
//! Implements: none. Names the bit of each kind of [`super::Payload`].

use crate::layout::Layout;
use crate::stack::AS_PRINTED;

use super::Payload;
use super::damage_sources::TurnFact;

/// The kinds of payload among a store's entries: its index by kind, so that a reader of a
/// kind with nothing live stops at one AND.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Kinds(pub(super) u32);

impl Kinds {
    pub(super) const LAYER: u32 = 1 << 0;
    pub(super) const MOVE: u32 = 1 << 1;
    pub(super) const RULE: u32 = 1 << 2;
    pub(super) const CAST: u32 = 1 << 3;
    pub(super) const COST: u32 = 1 << 4;
    pub(super) const REGENERATION: u32 = 1 << 5;
    pub(super) const PREVENTION: u32 = 1 << 6;
    pub(super) const COPY: u32 = 1 << 7;
    pub(super) const TEXT: u32 = 1 << 8;
    pub(super) const CONTROL: u32 = 1 << 9;
    pub(super) const EXTRA_TURN: u32 = 1 << 10;
    pub(super) const MANA: u32 = 1 << 11;
    pub(super) const IN_PHASE: u32 = 1 << 12;
    pub(super) const DAMAGE: u32 = 1 << 13;
    pub(super) const ENTERS_WITH: u32 = 1 << 14;
    pub(super) const REPLACING: u32 = 1 << 15;
    pub(super) const DAMAGE_SOURCE: u32 = 1 << 16;
    pub(super) const CARD_ABILITY: u32 = 1 << 17;
    pub(super) const NEXT_DRAW: u32 = 1 << 18;
    pub(super) const ENTRY_CHOICE: u32 = 1 << 19;
    pub(super) const ONE_TIME: u32 = 1 << 20;
    pub(super) const SPELL_CAST: u32 = 1 << 21;
    pub(super) const SPELL_RESOLVED: u32 = 1 << 22;
    pub(super) const NEXT_LOSS: u32 = 1 << 23;
    pub(super) const LINGERING: u32 = 1 << 24;
    /// Beside [`Kinds::RULE`], of a rule change that keeps a set of permanents.
    pub(super) const RULE_AMONG: u32 = 1 << 25;
    /// Beside [`Kinds::DAMAGE_SOURCE`]: what dealt the damage marked on a creature.
    pub(super) const MARKED_BY: u32 = 1 << 26;
    /// A sheet of stickers, a sticker on an object, or who may have one.
    pub(super) const STICKER: u32 = 1 << 27;
    /// The X or creator brought by a temporary copy effect ([`Payload::CopiedInherited`]).
    pub(super) const COPIED_INHERITED: u32 = 1 << 28;
}

impl<L: Layout> Payload<L> {
    /// Whether an entry with it may be on the game as a whole ([`super::Affects::Game`]): a change
    /// to mana, a change to every object's text, a note of damage, or a static ability that outlives
    /// its permanent.
    pub(super) fn is_of_the_game(self) -> bool {
        matches!(
            self,
            Payload::Mana(_)
                | Payload::DamageBy(..)
                | Payload::TurnFact(super::damage_sources::TurnFact::PermanentDamagedBy(..))
                | Payload::Text(_)
                | Payload::Lingering(_)
        )
    }

    /// The bit of its kind in a store's [`Kinds`].
    #[inline]
    pub(super) fn kind(self) -> u32 {
        match self {
            Payload::Layer(_) => Kinds::LAYER,
            Payload::Move(_) => Kinds::MOVE,
            Payload::Rule(_) | Payload::RuleBy(..) | Payload::RuleWith(..) => Kinds::RULE,
            Payload::RuleAmong(..) => Kinds::RULE | Kinds::RULE_AMONG,
            Payload::Cast(_) | Payload::CastExiledWith(_) | Payload::CastOncePerType(..) => {
                Kinds::CAST
            }
            Payload::Cost(_) => Kinds::COST,
            Payload::Regeneration(_) => Kinds::REGENERATION,
            Payload::Prevent(_) => Kinds::PREVENTION,
            // A token whose own abilities name words that a text change on its creator changed is
            // one with a changed text.
            Payload::Copy(values) if values.words_kept() != AS_PRINTED => Kinds::COPY | Kinds::TEXT,
            Payload::Copy(_) => Kinds::COPY,
            Payload::CopiedInherited(..) => Kinds::COPIED_INHERITED,
            Payload::Text(_) | Payload::RulesText(_) | Payload::RuleWords(..) => Kinds::TEXT,
            Payload::Control(..) => Kinds::CONTROL,
            Payload::ExtraTurn(..) => Kinds::EXTRA_TURN,
            Payload::Mana(_) => Kinds::MANA,
            Payload::InPhase(..) => Kinds::IN_PHASE,
            Payload::Damage(_) => Kinds::DAMAGE,
            Payload::EntersWith(..) | Payload::EntersWithBy(_) => Kinds::ENTERS_WITH,
            Payload::Replacing(_) | Payload::ReplacingAbout(..) | Payload::ReplacingFor(..) => {
                Kinds::REPLACING
            }
            Payload::TurnFact(TurnFact::MarkedBy(..)) => Kinds::DAMAGE_SOURCE | Kinds::MARKED_BY,
            Payload::DamageSource(_)
            | Payload::DamageToPlayer(..)
            | Payload::DamageBy(..)
            | Payload::TurnFact(_) => Kinds::DAMAGE_SOURCE,
            Payload::CardAbility(_)
            | Payload::CardJumpStart
            | Payload::CardBarred
            | Payload::CardEscape(_) => Kinds::CARD_ABILITY,
            Payload::NextDraw(_) => Kinds::NEXT_DRAW,
            Payload::NextLoss(_) => Kinds::NEXT_LOSS,
            Payload::EntryChoice(_) => Kinds::ENTRY_CHOICE,
            Payload::OneTime(_) => Kinds::ONE_TIME,
            Payload::SpellCast(..) => Kinds::SPELL_CAST,
            Payload::SpellResolved(_) => Kinds::SPELL_RESOLVED,
            Payload::Lingering(_) => Kinds::LINGERING,
            Payload::Sheet { .. }
            | Payload::Sticker { .. }
            | Payload::StickerHeir(_)
            | Payload::KnownSticker { .. } => Kinds::STICKER,
        }
    }
}
