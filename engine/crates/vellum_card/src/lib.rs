// Every reader must classify new vocabulary variants, and conversions must preserve the
// represented value. Cargo makes this crate inherit the workspace lint table as a unit.
#![deny(
    clippy::wildcard_enum_match_arm,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]

//! Vellum's card vocabulary: the types a card definition is written in.
//!
//! A card is a [`CardDef`] of [`Face`]s, each with its printed characteristics and its
//! [`Ability`]s. What an ability does is its [`Behavior`]: [`Effect`] data, which the engine's
//! interpreter runs and which tools read, or a [`Custom`] Rust function for what the
//! vocabulary cannot say yet. Everything here is `'static` data built in `const` context, so
//! a definition is a `static` with no startup cost.
//!
//! A question a card or the rules ask a player is a [`Prompt`]: a [`Purpose`] from a closed
//! list, answered in that purpose's [`Shape`] ([`prompt`]).
//!
//! This crate knows nothing of the game state. It depends on no other crate, and
//! holds the identifiers definitions share with the state ([`ids`]); the kernel crate depends
//! on this one.
//!
//! Each entry cites the Comprehensive Rules it says, at
//! <https://yawgatog.com/resources/magic-rules/>.

pub mod ability;
#[cfg(doctest)]
mod api_compile_fail;
mod bit_kinds;
pub mod characteristics;
pub mod check;
pub mod continuous;
pub mod cost;
pub mod counter;
pub mod decision;
mod deck_entry;
pub mod definition;
pub mod designations;
pub mod effect;
mod facts;
pub mod filter;
pub mod ids;
pub mod index;
mod iterate;
pub mod mana;
pub mod mana_notation;
pub mod naming;
pub mod phrases;
mod pile_side;
pub mod player_designation;
pub mod prompt;
mod sector;
pub mod shortcut;
pub mod supplement;
pub mod target;
mod teams;
pub mod throw;
pub mod trigger;
mod walk;
pub mod words;

pub use ability::{
    Ability, AbilityKind, ActivationReduction, Behavior, CommanderKeyword, CounterKeyword, Custom,
    DeckCondition, DeckRule, Designation, DraftNotes, Drafting, EARTHBEND_BECOMES,
    EARTHBEND_RETURN, EMBALMED, ENCORE_SACRIFICE_IX, ETERNALIZED, EachTurnAmong, EachTurnCast,
    EachTurnSays, ExtraModes, GIVEN_MADNESS_CAST, GIVEN_MIRACLE_CAST,
    GRANTED_ENCORE_FOR_MANA_VALUE, GRANTED_ENCORE_IX, GraveyardCopy, GraveyardLandPlay,
    GraveyardPlay, Limit, MADNESS_CAST, MOBILIZE_SACRIFICE, MYRIAD_EXILE, Modal, Mode, ModeCount,
    ModePicks, OpeningHand, Rulebreaker, SUSPECTED_KEYWORDS, SUSPEND_CAST, SUSPEND_MOST,
    SUSPEND_UPKEEP, Says, Timing,
};
pub use characteristics::{
    BasicLandTypes, Colors, DistinctTypes, Keywords, Subtype, Subtypes, Supertypes, Types,
};
pub use check::Malformed;
pub use continuous::{
    AFFINITY_FOR_ARTIFACTS, AbilityCost, AbilitySources, Added, Assigns, BlockedBy,
    CANT_BE_COUNTERED, ChosenKind, ChosenManaAmount, CostedAbilities, CrewPower, DETAINED,
    DamageMatch, Draws, Duration, EntryAction, EquipRule, ExiledCasts, FirstKeyword, FlashbackCost,
    GOADED, Governed, GraveyardCasts, Group, HandSize, IGNORED, Layer, LayerSpec, Lends, Lent,
    LentFrom, LentSpending, LinkedCast, MANA_ONLY_FROM_LANDS, MODIFY_PARTS, ManaChange,
    Modification, NEXT_SPELL_COSTS_LESS, NEXT_SPELL_HAS, NEXT_SPELL_LIFE_COST,
    NEXT_SPELL_OF_TYPE_FREE, NEXT_SPELL_REDUCTION, Named, ONLY_CHOSEN_ATTACK, PermanentRule,
    PlayerRules, Protection, PtSigns, RedirectedAmount, Replaced, Replacement, Rewrite, RuleChange,
    SeatDirection, SparedAuras, SpellCost, Tapped, TriggerCause, TriggerSources, UNDAUNTED,
    UnspentMana, When, names_maker, next_spell_of_type_free_rule,
};
pub use continuous::{AddedToken, SourceBound};
pub use cost::{
    AddedBy, AddedGrant, AddedKeyword, AnyNumber, Beheld, CastWindow, CastingKind, CastingKinds,
    CastingOption, Castings, Chosen, Cost, CostAction, CostKeyword, CostPart, ESCAPE_EXILES,
    FaceCosts, GrantedKeyword, KeyedGrant, KeyedGrants, KeyedPlace, Measure, OptionKind,
    OptionTrigger, ReducedBy, ReducingKeyword, Removed, RewritingKeyword, foretell_cost_for_less,
    reduced_mana_cost,
};
pub use counter::CounterKind;
pub use decision::DecisionKind;
pub use deck_entry::{DeckEntry, marked_entry};
pub use definition::{
    BESTOW_ENCHANT, CardDef, Door, FACE_DOWN, FACE_DOWN_ARTIFACT_5_5, FACE_DOWN_ARTIFACT_5_5_CARD,
    FACE_DOWN_COPY, FACE_DOWN_LAND_CARDS, FACE_DOWN_LANDS, FACE_DOWN_SPEC_CARDS, FACE_DOWN_SPECS,
    FACE_DOWN_TYPED, FACE_DOWN_TYPED_CARDS, FACE_DOWN_TYPED_WAYS, FACE_DOWN_WARD,
    FACE_DOWN_WARD_CARD, Face, FaceAbility, FaceDownSpecIx, FaceIx, FlavorWord, Join,
    ObjectAbility, Reference, ReferenceNoun, SetCode, WordPlace, Wording, card, card_with_shape,
    is_face_down_face,
};
pub use effect::AnteEffect;
pub use effect::BlockingTokens;
pub use effect::CardGrant;
pub use effect::CastSubstitute;
pub use effect::ExchangeZones;
pub use effect::Follow;
pub use effect::PlayerDamage;
pub use effect::PlayersEffect;
pub use effect::{ASSIMILATED, assimilate, assimilated_onto, enters_as_aura};
pub use effect::{
    Amount, Arrival, Attacking, Bring, CarriedPart, CastFace, CastTerms, ChoiceEffect, CoinFlips,
    ColorChooser, Comparison, Condition, ControlSpan, CopyChange, CopyException, CounterChoice,
    CounterEffect, CounteredTokens, DamageInstruction, Defenders, Departure, DieAdjustmentPayment,
    DieResult, DividedTotal, DoorChange, Drawers, Effect, ExileMatch, FaceDownWay, Found,
    GraveyardKeyword, GroupRoll, JointChoice, KeepEffect, KeptManaInColors, KeywordEffect,
    LibraryOrder, LibraryPosition, LibraryRest, LinkedChoice, ManaGain, ManaInColorsOf, Manifest,
    NextSpellFlash, NextTime, Objects, OnAStack, OneColorTerms, OwnRecipient, PaidAmount, Parity,
    PermitStatus, PickLimit, Players, PreventSide, Prevention, PutOnto, Quality, Recipients,
    RegenerateThen, Regeneration, ReplacementRoll, Roll, SizedTokens, Span, StackEffect, Stop,
    Taken, Tally, TargetChange, Throw, TimeOfDay, TransformedAttached, TurnDeed, TurnEffect,
    TurnPoint, TwoColorMana, UpkeepAction, UpkeepLimit, ZoneMoves,
};
pub use effect::{
    ByType, CastBudget, Choose, ChooseTotal, LeftRight, NumberRank, PERMANENT_TYPE_FILTERS, PutTo,
    RevealCapped, RevealSelection, Revealed, fraction,
};
pub use effect::{CombatEffect, DesignationEffect, FaceDownEffect, NextSpellEffect};
pub use effect::{EMPOWER_JACE_MOST, JACE_TOKEN, empower_jace};
pub use effect::{Foreseen, ResultsRead};
pub use facts::Quantities;
pub use filter::{CombatSide, Filter, GraveArrival, PastFact, SharedQuality, Stat, StatValue};
pub use ids::{Seat, StepSet, TurnPhase, TurnStep, Zone, ZoneSet};
pub use index::{AbilityIx, CastingIx, ExceptIx, GrantIx, ModeIx, SpecIx};
pub use iterate::OneAtATime;
pub use mana::Rider;
pub use mana::{
    ActionSet, AlsoPays, CASTS_SPELLS_ONLY, Hybrid, INTRINSIC_MANA, Kinds, ManaColor, ManaCost,
    ManaRestriction, ManaSet, Monocolored, Term, mana,
};
pub use phrases::{
    Army, COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD, COMMANDERS_IN_PLAY_OR_COMMAND_ZONE,
    not_creature_below_devotion, your_commander_in_command_zone,
};
pub use pile_side::PileSide;
pub use player_designation::PlayerDesignation;
pub use prompt::{DamageSharePart, Part, Place, Prompt, Purpose, Shape, StickerAsked};
pub use sector::Sector;
pub use shortcut::{
    Finish, ShortcutAlternative, ShortcutAnswer, ShortcutDef, ShortcutOption, ShortcutOutcome,
    ShortcutPick, ShortcutStep,
};
pub use supplement::{
    AttractionCard, AttractionPrint, Lights, NameMetric, SheetCard, SheetEntry, SheetId,
    StickerDef, StickerFace, StickerId, StickerKind, StickerSpec, Supplement,
};
pub use target::{
    Abilities, CarriedChoice, OpponentsChoice, PerPlayer, Takes, TargetKind, TargetSpec,
    TargetTone, TypesOfThat,
};
pub use teams::{TeamHands, TeamRules};
pub use trigger::{
    Act, Acts, CastNumber, Cause, DamageTaker, Dealing, DealtTo, Declared, Exact, ManaEvent,
    PlayKind, Room, Subject, Trigger, TriggerEvent,
};
pub use walk::{FilterIx, Node};
pub use words::{
    ColorWords, LandTypeWords, SubtypeWord, SubtypeWords, TextChange, TextWord, TextWords, Words,
};

/// Everything a card file uses: the vocabulary's types and its builders,
/// `use vellum_card::prelude::*;`.
pub mod prelude {
    pub use crate::CastSubstitute;
    pub use crate::CostKeyword;
    pub use crate::CounterChoice;
    pub use crate::FaceDownWay;
    pub use crate::OwnRecipient;
    pub use crate::PermanentRule;
    pub use crate::PlayerDamage;
    pub use crate::PlayersEffect;
    pub use crate::SourceBound;
    pub use crate::Throw;
    pub use crate::assimilate;
    pub use crate::definition::{doors, halves, room};
    pub use crate::discover;
    pub use crate::effect::build::*;
    pub use crate::effect::{CHOOSE_SECTOR, JACE_TOKEN, empower_jace};
    pub use crate::effect::{
        each_even, each_odd, each_result, grant_card_ability, rolled_exactly, row, row_up,
    };
    pub use crate::filter::stat::{
        base_power_is, base_toughness_is, mana_value_at_least, mana_value_at_most,
        mana_value_at_most_amount, mana_value_at_most_x, mana_value_even, mana_value_is,
        mana_value_is_x, mana_value_is_x_plus, mana_value_odd, power_above_base, power_at_least,
        power_at_most, total_power_and_toughness_at_most, toughness_at_least, toughness_at_most,
    };
    pub use crate::filter::{
        could_enchant, enchantable_by_all, has_dealt_combat_damage, has_rampage, has_tap_ability,
        nth_cast_by_its_caster, nth_cast_this_turn, prepared, represented_by_card,
        shares_color_with_library_top, two_colors, with_any_counter, with_commander_keyword,
        with_counter, with_counters_at_least, with_cumulative_upkeep, with_fading, with_least,
        with_level_up, with_modular,
    };
    pub use crate::landwalk_of_each_land_type;
    pub use crate::mana::Rider;
    pub use crate::phrases::{
        ACTIVE_PLAYER, ATTACHED_CANT_BE_SACRIFICED, ATTACHED_CANT_BE_TURNED_FACE_UP,
        ATTACHED_CANT_BECOME_SUSPECTED, ATTACHED_CANT_CREW, ATTACHED_CANT_TRANSFORM,
        ATTACKING_PLAYER, CANT_BE_ATTACKED, CANT_BE_SACRIFICED, DEFENDING_PLAYERS,
        HAD_BEFORE_DAMAGE, KEEPS_DAMAGE, LOSES_THIS_AND_BECOMES_AURA, MAY_STAY_TAPPED,
        NONBASIC_LANDWALKS, OPPONENT_WHOSE_TURN_IT_IS, PLAY_TOP_OF_THEIR_LIBRARY, SNOW_LANDWALKS,
        cant_gain_life, you_cant_sacrifice,
    };
    pub use crate::phrases::{
        COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD, COMMANDERS_IN_PLAY_OR_COMMAND_ZONE,
        LAND_REVEALED_COUNT, NONLAND_REVEALED_COUNT, PUT_YOUR_COMMANDER_INTO_YOUR_HAND,
        YOU_CONTROL_YOUR_COMMANDER, YOUR_COMMANDER, a_player_cast_at_least_last_turn, amass,
        another_owned_creature_dies, assigns_combat_damage, attack_as_though_hasty,
        attack_despite_defender, backup, backup_effects, battalion, blocked_by, bolster,
        clash_with_an_opponent, connives, connives_n, creature_you_control, crews_with,
        damage_at_least, damage_plus, damage_times, drain_each_opponent, earthbend_target,
        enters_tapped_with_counters, exile_this_instead_of_graveyard, firebending,
        firebending_mana, instant_or_sorcery, learn, no_spells_last_turn, nonbasic_land,
        not_creature_below_devotion, pack_tactics, partner_with_search, partner_with_trigger,
        populate, populate_attacking, power_is, pt_are, returns_as_an_enchantment, spell_mastery,
        stations_with_power_times, stations_with_toughness, tap_and_sacrifice, targets_this,
        toughness_is, unless_its_controller_pays, unprinted_token, unprinted_token_with_cost,
        visit, werewolf_back, werewolf_front, when_enters, when_leaves, when_unlocked,
        whenever_attacks, you_descended, you_gained_life_at_least, you_scried_or_surveilled,
        your_commander_in_command_zone,
    };
    pub use crate::sector::Sector;
    pub use crate::{
        AFFINITY_FOR_ARTIFACTS, Ability, AbilityCost, AbilityIx, AbilitySources, ActionSet,
        ActivationReduction, Acts, Added, AlsoPays, Amount, AnteEffect, Army, Arrival, Assigns,
        Attacking, BasicLandTypes, BlockedBy, BlockingTokens, Bring, ByType, CardDef, CastBudget,
        CastFace, CastNumber, CastTerms, CastingKind, CastingOption, Castings, Cause, ChoiceEffect,
        Choose, ChooseTotal, Chosen, ChosenKind, ChosenManaAmount, CoinFlips, Colors, CombatSide,
        CommanderKeyword, Comparison, Condition, CopyChange, CopyException, Cost, CostAction,
        CostPart, CostedAbilities, CounterEffect, CounterKeyword, CounterKind, CounteredTokens,
        CrewPower, DamageInstruction, DamageMatch, DeckCondition, DeckRule, Declared, Departure,
        DieAdjustmentPayment, DieResult, DraftNotes, Drafting, Duration, EMBALMED, ETERNALIZED,
        EachTurnAmong, EachTurnCast, Effect, EquipRule, ExceptIx, ExileMatch, ExtraModes, Face,
        FaceIx, Filter, FlashbackCost, FlavorWord, Found, Governed, GrantIx, GraveArrival,
        GraveyardLandPlay, GraveyardPlay, GroupRoll, HandSize, Join, KeepEffect, KeywordEffect,
        Keywords, Kinds, LayerSpec, Lends, Lent, LentFrom, LibraryOrder, LibraryPosition,
        LibraryRest, LinkedCast, ManaChange, ManaColor, ManaCost, ManaEvent, ManaGain,
        ManaRestriction, ManaSet, Measure, Modal, Mode, ModeCount, Modification, Named,
        NextSpellFlash, NextTime, NumberRank, Objects, OpeningHand, OptionKind, PaidAmount,
        PerPlayer, PickLimit, Place, PlayerDesignation, PlayerRules, Players, PreventSide,
        Prevention, Prompt, Protection, PtSigns, Purpose, PutOnto, PutTo, Quality, Recipients,
        RedirectedAmount, Reference, ReferenceNoun, Replacement, RevealCapped, RevealSelection,
        Revealed, Rewrite, Room, RuleChange, Rulebreaker, SUSPEND_CAST, SUSPEND_UPKEEP,
        ShortcutAlternative, ShortcutAnswer, ShortcutDef, ShortcutOption, ShortcutOutcome,
        ShortcutPick, ShortcutStep, SizedTokens, Span, SparedAuras, SpellCost, StackEffect, Stat,
        StatValue, Stop, Subtype, Subtypes, Supertypes, Taken, Tally, Tapped, TargetChange,
        TargetKind, TargetSpec, Term, TextWord, TextWords, TimeOfDay, Trigger, TriggerCause,
        TriggerEvent, TriggerSources, TurnDeed, TurnEffect, TurnPhase, TurnPoint, TurnStep,
        TwoColorMana, Types, UpkeepAction, UpkeepLimit, When, Wording, Zone, ZoneMoves, ZoneSet,
        card, card_with_shape, mana,
    };
    pub use crate::{CombatEffect, DesignationEffect, FaceDownEffect, NextSpellEffect};
    pub use crate::{NameMetric, SheetId, StickerKind, StickerSpec};
}
