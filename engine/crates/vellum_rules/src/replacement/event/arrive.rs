//! How a permanent enters the battlefield and the arrival step of the event pipeline.
//!
//! Implements: none. Applies prepared entry state during the event pipeline.

use vellum_kernel::{Attachment, mutate::Arrival, reference::Permanent};

use super::{EntryChange, EntryLink, Sink, entry_counters};
use crate::card::{CastingKinds, FaceIx, Keywords, Subtype};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::replacement::entry_choice::Tribute;
use crate::state::{AttackTarget, CounterKind, Link, Memo, State, Tracker};
use crate::table::{Capability, GameTable};

/// How a permanent enters, as decided by whatever puts it onto the battlefield, before the
/// replacement effects of §8.2 apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Entry<L: Layout = Small> {
    pub tapped: bool,
    /// Put onto the battlefield attacking this player or planeswalker
    /// (see [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)).
    pub attacking: Option<AttackTarget<L>>,
    /// Under this player's control rather than its owner's.
    pub controller: Option<Seat>,
    /// The player who played it (see [CR 305.1]), as a land or as the spell that resolves into
    /// it, for "creatures played by your opponents".
    ///
    /// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
    pub played_by: Option<Seat>,
    /// The face up.
    pub face: FaceIx,
    /// Counters it enters with ("enters with N time counters").
    pub counters: Option<(CounterKind, L::Count)>,
    /// Counters of another kind than [`Entry::counters`] that it enters with too, which
    /// another permanent's replacement gives it ("enters with an additional +1/+1 counter on
    /// it"), so a planeswalker keeps its loyalty and gets them both. Counters of the same kind
    /// are added to [`Entry::counters`] instead. The other kinds an effect gives are here too.
    /// They fill from the front ([`Entry::enters_with`]).
    pub additional: [Option<(CounterKind, L::Count)>; entry_counters::ADDITIONAL],
    /// What the permanent must be, as it would exist on the battlefield, to keep the counters above ([`entry_counters::CountersIf`]). `None` once that is
    /// decided, or when they are given whatever it is.
    pub counters_if: Option<entry_counters::CountersIf>,
    /// The lore counters of a Saga's intrinsic entering replacement (one, unless a replacement
    /// of counters changed the number), which can be placed alongside other entry counters.
    pub saga_lore: L::Count,
    /// An entry replacement gives this permanent the prepared designation (see CR 723.3a).
    pub preparation: Preparation,
    /// The answer to "unless you pay N life" when playing a land. An effect that puts
    /// the land onto the battlefield leaves this unset so the replacement can ask.
    pub pay_life: Option<bool>,
    /// The day or night designation it gives the game as it enters, if the game has neither
    /// ([`vellum_card::Rewrite::BecomesDay`]).
    pub time_of_day: Option<vellum_card::TimeOfDay>,
    /// Life as the permanent enters, before triggered abilities can change it.
    pub noted_life: Option<L::Life>,
    /// The life its controller paid as it entered ([`vellum_card::Rewrite::PayLifeAsEnters`]).
    pub life_paid: Option<L::Life>,
    /// Whether this entering permanent enters tapped if it is a land.
    pub lands_tapped: bool,
    /// Its controller paid, before the move, the cost a replacement that lets it enter only
    /// if paid asks: a land being played pays before it moves ([`crate::replacement::cost_to_enter`]).
    pub cost_paid: bool,
    /// The number of permanents it sacrificed to its devour ability as it entered (see
    /// CR 702.82b), remembered in a game with a card that asks ([`Memo::Devoured`]).
    pub devoured: L::Count,
    /// How many of those passed the filter its face asks about ([`Memo::DevouredMatching`]).
    pub devoured_matching: L::Count,
    /// The times its spell's multikicker or squad cost was paid (see CR 702.33c and
    /// see CR 702.157a), which the permanent remembers ([`Memo::Kicked`]) before any of its enters
    /// abilities checks an intervening "if" that counts them.
    pub kicked: L::Count,
    /// How many creatures convoked its spell (see CR 702.51a), which the permanent remembers
    /// ([`Memo::ConvokedBy`]) before any of its enters abilities reads the number.
    pub convoked: L::Count,
    /// The toughness of the creature sacrificed for its spell's emerge cost (see CR 702.119a),
    /// which the permanent remembers ([`Memo::EmergeToughness`]) before its enters abilities read it.
    pub emerge_toughness: L::Count,
    /// The keywords of the creature cards its spell's delve exiled, which the permanent remembers
    /// ([`Memo::DelvedKeywords`]) before the layers first apply to it.
    pub delved: Keywords,
    /// The creature type its spell's caster chose for a cost ([`vellum_card::CostPart::choose_kind`]),
    /// which the permanent remembers ([`Memo::Chosen`]) before the layers first apply to it.
    pub chosen_type: Option<vellum_kernel::chosen::ChosenValue<L>>,
    /// The object an ability of this permanent is linked to.
    pub link: EntryLink<L>,
    /// The mana value of the permanent its spell's cost returned to its owner's hand, for "X
    /// +1/+1 counters on him, where X is the mana value of the returned creature", or of the card
    /// its kicker discarded, for "where X is the discarded card's mana value". Zero for a
    /// permanent whose spell took neither, or that was not cast.
    pub returned: L::Count,
    /// The keywords it gains because its controller declined a counter it might have entered
    /// with: riot's haste (see CR 702.136a). They are carried here because the riot may be
    /// one another permanent grants, which the arriving permanent's face does not say.
    pub otherwise: Keywords,
    /// Whether the opponent chosen for its tribute had it enter with the tribute counters (see
    /// CR 702.104b), which it remembers ([`Memo::TributePaid`]).
    pub tribute: Tribute<L::Count>,
    /// What its spell was cast with ([`Memo`]): paid costs, X (see [CR 107.3m]), and mana spent.
    ///
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    pub paid: CastingKinds,
    pub x: L::Count,
    pub mana_spent: u32,
    pub color_spent: [L::Count; 6],
    /// How much of that mana each kind of source made, by the marks of the mana
    /// ([`Memo::ManaSpentFrom`]).
    pub spent_from: [L::Count; vellum_kernel::mana_memory::marks::MANA_MARKS],
    /// The object or player an Aura spell attaches to as it resolves (see CR 608.3c).
    pub attach: Option<Attachment<L::Slot>>,
    /// Changes it enters with and keeps as long as it stays ([`vellum_card::PutOnto`]'s
    /// `changed`): it is never on the battlefield without them (see CR 614.12).
    pub changed: Option<EntryChange<L>>,
    /// Creature types that other permanents give it in addition to its own, for as long as it
    /// stays ([`vellum_card::Rewrite::EntersWithCountersAs`]). They fill from the front
    /// ([`Entry::gains`]).
    pub gained: [Option<Subtype>; GAINED],
    /// The abilities of other permanents that change its types or size as it enters, for as long as
    /// it stays ([`vellum_card::Rewrite::EnterModified`]), and its own that gives it an ability
    /// ([`vellum_card::Rewrite::EntersWithCountersAndAbility`]). They fill from the front
    /// ([`Entry::is_modified_by`]).
    pub modified: [Option<&'static vellum_card::Replacement>; MODIFIED],
}

/// The most different creature types that replacements give one entering permanent.
const GAINED: usize = 4;

/// The most abilities that differ in how they change one entering permanent.
const MODIFIED: usize = 2;

impl<L: Layout> Entry<L> {
    /// Has it enter as a `subtype` too. One it already gains is not counted twice.
    pub(crate) fn gains(&mut self, subtype: Subtype) -> Result<(), Full> {
        if self.gained.contains(&Some(subtype)) {
            return Ok(());
        }
        let free = self.gained.iter_mut().find(|each| each.is_none());
        *free.ok_or_else(Full::here)? = Some(subtype);
        Ok(())
    }

    /// Has it enter changed as `replacement` says, and whether that is new: a second ability that
    /// says the same changes nothing more.
    pub(crate) fn is_modified_by(
        &mut self,
        replacement: &'static vellum_card::Replacement,
    ) -> Result<bool, Full> {
        if self.modified.contains(&Some(replacement)) {
            return Ok(false);
        }
        let free = self.modified.iter_mut().find(|each| each.is_none());
        *free.ok_or_else(Full::here)? = Some(replacement);
        Ok(true)
    }

    /// Whether an ability of another permanent makes it a creature as it enters.
    pub(crate) fn enters_as_a_creature(&self) -> bool {
        self.modified.iter().flatten().any(|replacement| {
            matches!(replacement.rewrite, vellum_card::Rewrite::EnterModified(changes)
                if changes.iter().any(|change| matches!(change,
                    vellum_card::Modification::AddTypes(types)
                        if types.contains(vellum_card::Types::CREATURE))))
        })
    }

    /// How a token that a replacement effect adds to the tokens entering this way enters
    /// ([`vellum_card::Rewrite::PlusToken`]): as they do, but with nothing that is each other
    /// token's own, its face, its size, its abilities or what it is attached to.
    pub(super) fn of_added(self) -> Entry<L> {
        Entry {
            tapped: self.tapped,
            attacking: self.attacking,
            controller: self.controller,
            counters: self.counters,
            ..Entry::default()
        }
    }
}

/// The preparation designation an entry replacement can give an arriving permanent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Preparation {
    #[default]
    Unprepared,
    Prepared,
}

/// Gives the arriving permanent what it enters with, records its spell memos, and tracks entry.
pub(crate) fn arrive<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    entry: Entry<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    s.track(t, Tracker::EnteredThisTurn, permanent);
    // A land entering under `lands_tapped` enters tapped as a replacement condition (see CR 614.1c).
    // Read copiable types because derived characteristics are dirty during batch arrival.
    let tapped = entry.tapped
        || (entry.lands_tapped
            && s.copiable(slot)
                .types(t)
                .intersects(vellum_card::Types::LAND));
    let arrival = Arrival {
        tapped,
        attacking: entry.attacking,
        controller: entry.controller,
        face: entry.face,
        counters: entry.counters,
        attach: entry.attach,
    };
    s.arrive(permanent, arrival)?;
    if t.can(Capability::ReadsEntriesSinceTurn) {
        s.note_entered(slot)?;
    }
    if entry.attach.is_some() && t.subtypes().has(Subtype::Equipment).possible() {
        crate::actions::attach::stop_being_a_creature(s, t, permanent)?;
    }
    if let Some(change) = entry.changed {
        super::super::entry_choice::changed_as_entered(s, t, permanent, change)?;
    }
    if entry.gained[0].is_some() {
        super::super::entering::gained_types(s, t, permanent, entry.gained)?;
    }
    if entry.modified[0].is_some() {
        super::super::entering::modified_as_entered(s, t, permanent, entry.modified)?;
    }
    if entry.additional[0].is_some() {
        entry_counters::additional(s, permanent, entry.additional)?;
    }
    if let Some(life) = entry.noted_life {
        s.remember(
            slot,
            Memo::NotedLife(vellum_kernel::memos::PackedLife(life)),
        )?;
    }
    if let Some(life) = entry.life_paid {
        s.remember(
            slot,
            Memo::EntryLifePaid(vellum_kernel::memos::PackedLife(life)),
        )?;
    }
    if let Some(time) = entry.time_of_day {
        crate::turn::day_night::entered_making(s, t, time);
    }
    if entry.saga_lore > L::Count::default() {
        crate::saga::place_entry_lore(s, permanent, entry.saga_lore)?;
    }
    if !entry.paid.is_empty() {
        s.remember(slot, Memo::Paid(entry.paid))?;
    }
    if !vellum_kernel::Number::is_zero(entry.x) {
        s.remember(slot, Memo::X(entry.x))?;
    }
    if entry.mana_spent > 0 {
        crate::casting::remember_mana_spent(s, slot, entry.mana_spent, entry.color_spent)?;
    }
    if entry.spent_from != <[L::Count; _]>::default() {
        crate::casting::remember_mana_sources(s, slot, entry.spent_from)?;
    }
    if !vellum_kernel::Number::is_zero(entry.devoured) {
        super::super::entry_choice::remember_devoured(s, t, slot, &entry)?;
    }
    if !vellum_kernel::Number::is_zero(entry.kicked) {
        s.remember(slot, Memo::Kicked(entry.kicked))?;
    }
    if !vellum_kernel::Number::is_zero(entry.convoked) {
        s.remember(slot, Memo::ConvokedBy(entry.convoked))?;
    }
    if !vellum_kernel::Number::is_zero(entry.emerge_toughness) {
        s.remember(slot, Memo::EmergeToughness(entry.emerge_toughness))?;
    }
    if !entry.delved.is_empty() {
        s.remember_delved(slot, entry.delved)?;
    }
    if let Some(chosen) = entry.chosen_type {
        s.remember(slot, Memo::Chosen(chosen))?;
    }
    if let EntryLink::Creator(creator) = entry.link {
        s.remember(slot, Memo::CreatedBy(creator))?;
    } else if let EntryLink::Exiled(from) = entry.link {
        s.relink_exiled(from, s.object_ref(slot));
    } else if let EntryLink::Shared(from) = entry.link {
        share_exiled(s, t, slot, from)?;
    }
    if !entry.otherwise.is_empty() {
        super::super::entry_choice::gain_otherwise(s, t, permanent, entry.otherwise)?;
    }
    if matches!(entry.tribute, Tribute::Paid { .. }) {
        s.remember(slot, Memo::TributePaid)?;
    }
    Ok(())
}

/// Records which resolving ability put `permanent` onto the battlefield, if one did
/// ([`Sink::put_by`]).
#[cold]
#[inline(never)]
pub(crate) fn note_put_by<L: Layout>(
    s: &mut State<L>,
    sink: &Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    if let Some(by) = sink.put_by
        && by.cards.contains(permanent.slot())
    {
        s.note_entered_with_ability(permanent.into(), by.source, by.card, by.ability)?;
    }
    Ok(())
}

/// Has the permanent in `slot` share the cards exiled with `from`, as it enters.
fn share_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Link<L>,
) -> Result<(), Full> {
    let to = s.object_ref(slot);
    s.share_exiled(from, to)?;
    // The permanent's abilities refer to what it was handed, as well as the abilities of the card
    // that exiled it (see [`State::note_exiling_card`]).
    if t.can(Capability::LendsAbilities) {
        let (card, _) = s.definition(slot).record(t);
        s.note_exiling_card(t, s.exiled_by_abilities_of(to), card)?;
    }
    Ok(())
}
