//! Which events a game may listen for while several copies of one effect resolve as one.
//!
//! Implements: none. Guards the closed forms of its parent module.

use vellum_kernel::event::Listens;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::State;
use crate::table::GameTable;

/// An effect whose copies its parent module carries out as one larger effect.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Linear {
    GainLife,
    LoseLife,
    DealDamage,
    AddCounters,
    CreateTokens,
    Mill,
    Draw,
}

const fn kinds(of: &[EventKind]) -> Listens {
    let (mut all, mut i) = (Listens::NONE, 0);
    while i < of.len() {
        all = all.union(Listens::event(of[i]));
        i += 1;
    }
    all
}

/// The kinds of event that none of these effects causes as it is carried out. What state-based
/// actions do afterwards is no part of it, since the copies stop at the first that is lethal.
const CAUSED_BY_NONE: Listens = kinds(&[
    EventKind::Attack,
    EventKind::Step,
    EventKind::Cast,
    EventKind::Dies,
    EventKind::Discard,
    EventKind::Leaves,
    EventKind::Targeted,
    EventKind::Mutated,
    EventKind::TurnedFaceUp,
    EventKind::Chapter,
    EventKind::ClassLevel,
    EventKind::BecomesMonstrous,
    EventKind::Block,
    EventKind::DesignationTaken,
    EventKind::CombatDamageBatch,
    EventKind::LeavesGraveyard,
    EventKind::Blocked,
    EventKind::Tapped,
    EventKind::Untapped,
    EventKind::Sacrificed,
    EventKind::Cycled,
    EventKind::Crime,
    EventKind::SpellCopied,
    EventKind::Transformed,
    EventKind::RingTempted,
    EventKind::TappedForMana,
    EventKind::DiscardBatch,
    EventKind::Played,
    EventKind::PlayerLost,
    EventKind::ControlChanged,
    EventKind::PutIntoExile,
    EventKind::DoorUnlocked,
    EventKind::BecomesAttached,
    EventKind::TappedTogether,
    EventKind::UntappedInStep,
    EventKind::BecomesPlotted,
    EventKind::ExiledToCraft,
    EventKind::FinalSagaChapter,
    EventKind::PhasesIn,
    EventKind::ManaAbilityResolved,
    EventKind::DieRolled,
    EventKind::FlipWon,
    EventKind::DiscardedByOpponent,
    EventKind::BecomesRenowned,
    EventKind::BecomesUnattached,
    EventKind::Fights,
    EventKind::DestroyedByOpponent,
    EventKind::PutIntoLibrary,
]);

impl Linear {
    /// The other kinds of event that this effect does not cause, or that say of the one larger
    /// effect how many copies it stands for.
    ///
    /// A kind named neither here nor in [`CAUSED_BY_NONE`] has each copy resolve by itself. No
    /// effect has [`EventKind::State`]: a state trigger may trigger between two copies (see CR 603.8).
    const fn safe_beside(self) -> Listens {
        match self {
            Linear::GainLife => kinds(&[
                // One gain for all the copies says how many events it stands for (`life::gain_apart`).
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Tokens,
                EventKind::Draw,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::LifeLost,
                EventKind::CountersPut,
                EventKind::Acted,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::LifeLostExactly,
                EventKind::PutIntoGraveyard,
            ]),
            Linear::LoseLife => kinds(&[
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Tokens,
                EventKind::Draw,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::CountersPut,
                EventKind::Acted,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::PutIntoGraveyard,
            ]),
            Linear::DealDamage => kinds(&[
                // The counters that infect and wither put are asked about by the caller.
                EventKind::Enters,
                EventKind::Tokens,
                EventKind::Draw,
                EventKind::CountersPut,
                EventKind::Acted,
                EventKind::PutIntoGraveyard,
            ]),
            Linear::AddCounters => kinds(&[
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Tokens,
                EventKind::Draw,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::LifeLost,
                EventKind::Acted,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::LifeLostExactly,
                EventKind::PutIntoGraveyard,
            ]),
            Linear::CreateTokens => kinds(&[
                // A stack that enters says how many tokens it holds. "One or more" and targeted
                // enters triggers are checked in `hears_entries_together` below.
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Draw,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::LifeLost,
                EventKind::CountersPut,
                EventKind::Acted,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::LifeLostExactly,
                EventKind::PutIntoGraveyard,
            ]),
            Linear::Mill => kinds(&[
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Tokens,
                EventKind::Draw,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::LifeLost,
                EventKind::CountersPut,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::LifeLostExactly,
            ]),
            Linear::Draw => kinds(&[
                EventKind::Enters,
                EventKind::Damage,
                EventKind::Tokens,
                EventKind::CountersRemoved,
                EventKind::DealtDamage,
                EventKind::LifeGained,
                EventKind::LifeLost,
                EventKind::CountersPut,
                EventKind::Acted,
                EventKind::DealtTotal,
                EventKind::ExcessDamage,
                EventKind::PlayerCounters,
                EventKind::LifeLostExactly,
                EventKind::PutIntoGraveyard,
            ]),
        }
    }
}

/// Whether something in the game may tell several copies of `effect` that resolve one after the other
/// from one effect as large as all of them: "whenever a player loses life" triggers for each.
pub(super) fn tells_copies_apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    effect: Linear,
) -> Result<bool, Full> {
    let safe = CAUSED_BY_NONE.union(effect.safe_beside());
    if !t.listens_anywhere().without(safe).is_empty() {
        return Ok(true);
    }
    Ok(effect == Linear::CreateTokens && crate::stack::trigger::hears_entries_together(s, t)?)
}
