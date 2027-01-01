//! `Effect`: what a spell or ability does as it resolves, as data.
//!
//! An effect is a tree of instructions, each one the Comprehensive Rules define, over four
//! kinds of expression: which objects ([`Objects`]), which players ([`Players`]), how many
//! ([`Amount`]) and whether ([`Condition`]). Every node is `Copy` and built in `const`
//! context, with children behind `&'static` references, so a definition is a `static`.
//!
//! # Saying what the card says
//!
//! An entry is designed from its rule and says the card's words, not what they come to in a
//! two-player game: "each opponent" is [`Players::EachOpponent`] and "target
//! opponent" is [`Players::Target`], though both name the same player today. Which players a
//! target may be is its [`crate::TargetSpec`]'s to say, in the same words
//! ([`crate::Filter::Whose`]).
//!
//! # What the instruction before did
//!
//! Card text refers back to what it just did: "exile it", "that many", "if you do". Here
//! those are [`Objects::Those`], [`Amount::ThatMany`] and [`Condition::Did`], and each means
//! the outcome of the instruction before the one that reads it: the objects it acted on, as
//! they are now ([CR 400.7j](https://yawgatog.com/resources/magic-rules/#R4007j): "If an
//! effect causes an object to move to a public zone, other parts of that effect can find that
//! object"), how many or how much it did, and whether it did anything. The outcome of a
//! [`Effect::Sequence`] is its last instruction's; of an [`Effect::If`], [`Effect::May`] or
//! [`Effect::Unless`], what it ran, or nothing when it ran nothing; of an
//! [`Effect::ForEachPlayer`], every player's together. An [`Effect::DealDamage`] did
//! something only if it dealt damage to a player ("If a player is dealt damage this way"), not
//! when all its damage went to permanents or was prevented. The objects it acted on are the
//! permanents that were dealt damage, so "a permanent dealt damage this way" is
//! [`Objects::Those`] after it. An [`Effect::Tap`] or [`Effect::Untap`] acted on every
//! permanent it names, one that was tapped or untapped already among them, but did something
//! only to those it turned, which [`Amount::ThatMany`] counts. A [`KeywordEffect::Behold`]
//! acted on nothing: the objects are still those of the instruction before it, and it did
//! something if an object was beheld. The first instruction of a nested effect reads what the
//! enclosing one would. Nothing is named and nothing is looked up by name: a reference is a
//! value of its expression type.

mod amount;
mod ante;
mod asks;
mod assimilate;
mod blocking_tokens;
mod bring;
pub mod build;
mod by_choice;
mod card_grant;
mod changes;
mod choice_rules;
mod choices;
mod coins;
mod condition;
mod control_span;
mod counter_choices;
mod counter_effect;
mod damage_instruction;
mod departure;
mod dice;
mod doors;
mod draws;
mod enters;
mod enters_as_aura;
mod exchange;
mod throw;
mod turn_effect;
pub use exchange::{ExchangeZones, exchange_hand_and_graveyard};
mod extra_turn;
mod face_down;
mod foresee;
mod found;
pub use extra_turn::ExtraTurn;
pub use found::Found;
mod cast_budget;
mod graveyard_keyword;
mod instruction;
mod joint;
mod keep;
mod keyword;
mod linked;
mod mana_gain;
mod next_spell;
mod next_time;
mod on_a_stack;
mod one_color;
mod operands;
mod own_recipient;
mod pick_limit;
mod player_groups;
mod reference;
mod regeneration;
pub use regeneration::RegenerateThen;
mod runs;
mod stack;
mod taken_filters;
mod takes;
mod tally;
mod terms;
mod tone;
mod transformed_attached;
mod traversal;
mod turn_deed;
mod vote;
pub(crate) use vote::VotedFor;

pub use amount::{Amount, DividedTotal, PaidAmount, Quality};
mod fraction;
pub use ante::AnteEffect;
pub use assimilate::{ASSIMILATE_CHANGES, ASSIMILATED, assimilate, assimilated_onto};
pub use blocking_tokens::BlockingTokens;
pub use bring::Bring;
pub use by_choice::ByChoice;
pub use card_grant::{CardGrant, gain_in_exile, grant_card_ability, grant_spell_ability};
pub use cast_budget::CastBudget;
pub use choices::{
    ChoiceEffect, LeftRight, NumberRank, PERMANENT_TYPE_FILTERS, RevealCapped, RevealSelection,
};
pub use coins::CoinFlips;
pub use condition::{Comparison, Condition, PlayerDamage, TurnPoint, during};
pub use control_span::ControlSpan;
pub use counter_choices::CounterChoice;
pub use counter_effect::CounterEffect;
pub use damage_instruction::DamageInstruction;
pub use departure::Departure;
pub use dice::{
    DieAdjustmentPayment, DieResult, GroupRoll, Parity, ReplacementRoll, Roll, each_even, each_odd,
    each_result, rolled_exactly, row, row_up,
};
pub use doors::DoorChange;
pub use draws::Drawers;
pub use enters_as_aura::enters_as_aura;
pub use face_down::{FaceDownWay, Manifest};
pub use foresee::{Foreseen, ResultsRead};
pub use found::ByType;
pub use fraction::fraction;
pub use graveyard_keyword::GraveyardKeyword;
pub use instruction::Effect;
pub use joint::JointChoice;
pub use keep::KeepEffect;
pub use keyword::{
    CHOOSE_SECTOR, CombatEffect, DesignationEffect, EMPOWER_JACE_MOST, FaceDownEffect, JACE_TOKEN,
    KeywordEffect, NextSpellEffect, UpkeepAction, UpkeepLimit, each_player::PlayersEffect,
    empower_jace,
};
pub use linked::LinkedChoice;
pub use mana_gain::ManaGain;
pub use next_spell::{NextSpellFlash, free_spells, names_chosen_card_type, storm_spells};
pub use next_time::NextTime;
pub use on_a_stack::OnAStack;
pub use one_color::{ColorChooser, KeptManaInColors, ManaInColorsOf, OneColorTerms, TwoColorMana};
pub use operands::Operands;
pub use own_recipient::OwnRecipient;
pub use pick_limit::PickLimit;
pub use reference::{CarriedPart, Objects, Players, Recipients};
pub use stack::{StackEffect, TargetChange};
pub use tally::{Span, Tally, ZoneMoves};
pub use terms::CastSubstitute;
pub(crate) use terms::INTO_HAND;
pub use terms::{
    Arrival, Attacking, CastFace, CastTerms, CopyChange, CopyException, CounteredTokens, Defenders,
    ExileMatch, Follow, LibraryOrder, LibraryPosition, LibraryRest, MOST_ARRIVAL_COUNTERS,
    PermitStatus, PreventSide, Prevention, PutOnto, Regeneration, SizedTokens, Stop, Taken,
    TimeOfDay,
};
pub use terms::{Choose, ChooseTotal, PutTo, Revealed};
pub use throw::Throw;
pub(crate) use tone::{attached_face_tone, attaches_this_to};
pub use transformed_attached::TransformedAttached;
pub(crate) use traversal::Branches;
pub use turn_deed::TurnDeed;
pub use turn_effect::TurnEffect;

impl Effect {
    /// No instruction: what an ability that never resolves does, such as a static ability.
    pub const NOTHING: Effect = Effect::Sequence(&[]);
}
