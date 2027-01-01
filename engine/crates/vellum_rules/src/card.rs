//! Card definitions: the vocabulary of `vellum_card`, re-exported for the engine's callers,
//! and the result type of an ability's Rust body (architecture §6.1, §6.2, decision D1).
//!
//! Every definition type is `'static` table data shared by all threads. `State` never holds
//! one; it stores game-table indices (§6.4) and ability indices instead.
//!
//! Implements: none. Re-exports card vocabulary and defines resolution results.

use crate::fixed::Full;

pub use vellum_card::definition::Shape as CardShape;
pub use vellum_card::{
    Abilities, Ability, AbilityIx, AbilityKind, Act, Amount, AnyNumber, AttractionPrint,
    BasicLandTypes, Behavior, Bring, CardDef, CastTerms, CastingIx, CastingKind, CastingKinds,
    CastingOption, Castings, ChoiceEffect, Choose, Chosen, ChosenKind, Colors, CombatEffect,
    Comparison, Condition, Cost, CostAction, CostPart, CounterEffect, Custom, DamageInstruction,
    DamageSharePart, Designation, Door, Drawers, Duration, Effect, EntryAction, ExceptIx,
    FACE_DOWN, FACE_DOWN_COPY, FACE_DOWN_WARD, Face, FaceAbility, FaceDownEffect, FaceDownWay,
    FaceIx, Filter, FilterIx, Finish, Found, Governed, GrantIx, Hybrid, INTRINSIC_MANA, KeepEffect,
    KeywordEffect, Keywords, Layer, LayerSpec, Limit, ManaColor, ManaCost, ManaGain, ManaSet,
    Measure, Modal, Mode, ModeIx, ModePicks, Modification, Node, ObjectAbility, Objects,
    OneAtATime, OptionKind, OptionTrigger, Part, PileSide, Place, Players, Prompt, Protection,
    Purpose, PutTo, Quantities, Recipients, Replaced, Replacement, Rewrite, RuleChange, Says,
    Shape, SheetId, ShortcutDef, ShortcutOutcome, ShortcutPick, ShortcutStep, Span, SpecIx,
    StackEffect, StatValue, Subject, Subtype, SubtypeWords, Subtypes, Supertypes, Taken, Takes,
    Tally, TargetKind, TargetSpec, TargetTone, TextWord, Throw, Timing, Trigger, TriggerEvent,
    TurnEffect, Types, Words, ZoneSet, counter_kinds, mana, throw,
};
pub use vellum_card::{
    AddedKeyword, CostKeyword, GrantedKeyword, KeyedGrant, KeyedGrants, ReducedBy, ReducingKeyword,
    RewritingKeyword,
};

/// The result of a body, and of any step of a resolution that can stop it early. The engine
/// keeps a question with the choice record rather than in the `Err`, so `Flow` stays one byte
/// wide.
pub type Flow = Result<(), Stop>;

/// Why a resolution stopped before its end (the crate's contract, "How a resolution stops").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It asked a question its answer source could not answer yet (§7.3): it is run again
    /// from the top once the answer is on the record.
    Pause,
    /// A fixed capacity ran out (§12.3): the game stalls, and goes on in the layout whose
    /// lists grow.
    Full(Full),
    /// The effect ended the turn (see [CR 725.1]). It already exiled the resolving
    /// spell or ability and performed the transition to cleanup.
    ///
    /// [CR 725.1]: https://yawgatog.com/resources/magic-rules/#R7251
    EndTurn,
    /// The effect ended the combat phase (see [CR 725.2]). It already exiled the resolving
    /// spell or ability and began the next phase.
    ///
    /// [CR 725.2]: https://yawgatog.com/resources/magic-rules/#R7252
    EndCombatPhase,
    /// The resolving ability restarted the game. The old resolution and its stack are gone.
    RestartGame,
}

impl From<Full> for Stop {
    #[inline]
    fn from(full: Full) -> Stop {
        Stop::Full(full)
    }
}
