//! Adding mana that remembers to a pool, and spending it.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::{Behavior, Effect, Players};
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::reference::Permanent;

use super::marked::{marks_of, remember_one};
use super::{Paying, chosen_type};
use crate::card::ManaColor;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Continuous, Duration, ObjectRef, State, Subject};
use crate::table::GameTable;

/// Adds mana in the amount left after replacements. Each unit has its own entry in the
/// pool and remembers the ability's spending restriction and what it reads from its
/// source (see CR 106.6).
pub(in crate::mana) fn add_amount<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: Permanent<L>,
    ability: &'static vellum_card::Ability,
    color: ManaColor,
    amount: u64,
) -> Result<(), Full> {
    crate::coverage::hit(ability);
    debug_assert!(
        matches!(
            ability.body(),
            Behavior::Data(
                &Effect::AddMana {
                    player: Players::You,
                    ..
                } | &Effect::AddProduct {
                    player: Players::You,
                }
            )
        ),
        "a restricted mana ability only adds mana"
    );
    let mana = RememberedMana {
        color,
        // Of the permanent it was: the ability's cost may have sacrificed it.
        marks: marks_of(s, t, source.into()),
        ..made_by(s, t, source.slot(), ability).expect("a restricted mana ability")
    };
    let player = s.controller(source.slot());
    add_units(s, sink, source.into(), player, mana, amount)?;
    crate::continuous::layers::refresh(s, t, sink)
}

/// What each unit of mana that `ability` of the permanent in `slot` makes remembers, whatever
/// its color: `None` for an ability whose mana is not restricted.
pub(in crate::mana) fn made_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> Option<RememberedMana<L>> {
    let restriction = ability.spend()?;
    Some(RememberedMana {
        color: ManaColor::Colorless,
        restriction: t.restriction_id(restriction).expect("numbered"),
        chosen_type: chosen_type(s, slot),
        marks: marks_of(s, t, s.object_ref(slot)),
        source: s.definition(slot).record(t).0,
    })
}

/// Adds `amount` units of `mana` to `player`'s pool, each an entry of its own.
pub(in crate::mana) fn add_units<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    mana: RememberedMana<L>,
    amount: u64,
) -> Result<(), Full> {
    let source = Some(source);
    for _ in 0..amount {
        let added = s.add_remembered_mana(player, source, mana)?;
        sink.note_from(source, added);
    }
    Ok(())
}

/// Spends the mana that remembers at `index` in `player`'s pool on what `paying` is for. Its
/// rider, if it has one, becomes a rule change on the spell, for as long as the spell stays
/// on the stack (CR 106.6), whose card is the source of the mana.
pub(in crate::mana) fn spend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    index: usize,
    paying: Paying<L>,
) -> Result<ManaColor, Full> {
    let mana = s.spend_remembered_mana(player, index);
    debug_assert!(
        paying.accepts(t, mana.restriction, mana.chosen_type),
        "mana spent on what its restriction refuses"
    );
    if let (Some(rider), Some(spell)) = (t.restriction(mana.restriction).rider, paying.object) {
        let id = t.rule_id(rider).expect("a rider the game numbered");
        let change = Continuous::Rule(Subject::Object(spell.into()), id);
        s.start_effect(mana.source, change, Duration::Indefinite)?;
    }
    remember_one(s, &paying, mana.marks)?;
    Ok(mana.color)
}
