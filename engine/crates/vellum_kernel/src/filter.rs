//! Evaluating a [`Filter`], the predicates targets and affected sets are written in
//! (architecture §6.2), against a game state.
//!
//! Implements: CR 102.2

mod activated;
mod amounts;
mod combined;
mod names;
mod no_abilities;
mod warp;

pub use vellum_card::Filter;
use vellum_card::{
    CardDef, ChosenKind, Colors, Comparison, Face, FaceIx, Keywords, Players, Stat, StatValue,
    Words, Zone,
};

pub use self::activated::prints_one as prints_activated_ability;
pub(crate) use self::amounts::reads_mana_value_of;
pub(crate) use self::combined::passes_so_far;
pub use self::combined::{attacks_one_of, creature_types, targets_match};
use self::combined::{combined, unblocked};
pub use self::names::same_name;
pub use self::no_abilities::prints_none as prints_no_abilities;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{Flag, State};
use crate::table::{Capability, GameTable};

/// What a [`Filter`] accepts in a game. Evaluating one is a pass over a candidate set; the
/// hot ones become ANDs over per-slot attribute bitboards as the cards that need them arrive.
///
/// The filter is vocabulary (`vellum_card`), which knows nothing of the state, so its meaning
/// is this trait: bring it into scope to evaluate one.
///
/// A filter is read for the spell or ability it is part of: `you` is its controller, and
/// `words` are the text changes of the object it is printed on ([`State::words_of`]), through
/// which the color words and subtypes it names are read ([`vellum_card::words`]).
pub trait Evaluate {
    /// Whether the object in `slot` passes, evaluated for player `you` through `words`,
    /// where X is 0.
    fn matches<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
    ) -> bool {
        self.matches_x(s, t, slot, you, words, 0)
    }

    /// Whether the object in `slot` passes, evaluated for player `you` through `words` and
    /// the value `x` of X.
    fn matches_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> bool;

    /// Like [`Self::matches_x`], preserving the full X of a spell in the large layout.
    fn matches_wide<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u64,
    ) -> bool;

    /// The members of `within` that pass, where X is 0.
    fn select<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        within: Bitboard<L::Slot>,
        you: Seat,
        words: &Words,
    ) -> Bitboard<L::Slot> {
        self.select_x(s, t, within, you, words, 0)
    }

    /// The members of `within` that pass, for the value `x` of X.
    fn select_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        within: Bitboard<L::Slot>,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> Bitboard<L::Slot> {
        within.filter(|slot| self.matches_x(s, t, slot, you, words, x))
    }
}

/// The layers' results for the object `o` in `slot`, if it is a permanent. Always inline: nearly
/// every filter test asks it, and the compiler leaves it out of line as the filters grow, which
/// cost the champion benchmark 1% of its instructions.
#[allow(clippy::inline_always)]
#[inline(always)]
fn derived_of<'a, L: Layout>(
    s: &'a State<L>,
    o: &crate::object::Object<L>,
    slot: L::Slot,
) -> Option<&'a crate::state::Derived<L>> {
    if o.on_battlefield() {
        Some(s.derived(slot))
    } else {
        None
    }
}

impl Evaluate for Filter {
    #[inline]
    fn matches_wide<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u64,
    ) -> bool {
        match u32::try_from(x) {
            Ok(x) => self.matches_x(s, t, slot, you, words, x),
            Err(_) => combined(self, s, t, slot, you, words, x),
        }
    }

    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    fn matches_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> bool {
        let o = s.object(slot);
        let face = || s.definition(slot).face(t);
        // A permanent's characteristics are the layers' results. Anything else's are its
        // face's while no effect reaches other zones, and the kernel's reads of them
        // otherwise ([`crate::query::zone_characteristics`]), out of line.
        let elsewhere = || {
            (s.reaches_elsewhere() || t.can(Capability::OtherZoneCharacteristics))
                .then(|| s.elsewhere(t, slot))
        };
        match *self {
            Filter::Any => true,
            Filter::Types(types) => match derived_of(s, o, slot) {
                Some(d) => d.types,
                None => elsewhere().map_or_else(|| face().types, |c| c.types),
            }
            .intersects(types),
            Filter::Supertypes(supertypes) => match derived_of(s, o, slot) {
                Some(d) => d.supertypes,
                None => elsewhere().map_or_else(|| face().supertypes, |c| c.supertypes),
            }
            .intersects(supertypes),
            Filter::SubtypeWord(word) => {
                let subtype = word.read(words);
                match derived_of(s, o, slot) {
                    Some(d) => d.subtypes.contains(t.subtypes(), subtype),
                    None => match elsewhere() {
                        Some(c) => c.subtypes.contains(t.subtypes(), subtype),
                        // The candidate's type line is its own text, read through its own
                        // words.
                        None => face().subtypes.read(&s.words_of(slot)).contains(subtype),
                    },
                }
            }
            Filter::Keywords(keywords) => s.keywords(t, slot).matches(keywords),
            Filter::ColorWords(colors) => match derived_of(s, o, slot) {
                Some(d) => d.colors,
                None => elsewhere().map_or_else(|| face().colors, |c| c.colors),
            }
            .intersects(colors.read(words)),
            // The object's colors after characteristic-defining abilities (see CR 105.2c), so a
            // card with devoid is colorless wherever it is.
            Filter::Colorless => s.colors(t, slot).is_empty(),
            Filter::Colored => !s.colors(t, slot).is_empty(),
            // See CR 105.2b: "A multicolored object is two or more of the five colors."
            Filter::Multicolored => s.colors(t, slot).is_multicolored(),
            // See CR 108.4a: a card that is no permanent or spell has no controller, and "its
            // owner" is used instead, which is what the query answers ([`State::controller`]).
            // A card in a shared library or graveyard has no owner and is each player's, as
            // for `Owned`. A permanent is in neither, so it is not asked.
            Filter::Whose(players) => match derived_of(s, o, slot) {
                Some(d) => is_for_x(players, d.controller, you, x),
                None => {
                    is_for_x(players, o.base_controller, you, x)
                        || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
                }
            },
            // A card in a shared library or graveyard is each player's (the shared-deck
            // format: "Anything referring to 'your' graveyard or library is referencing the
            // shared zone").
            Filter::Owned(players) => owned(s, slot, players, you, x),
            Filter::OwnedByController => owned_by_controller(s, slot),
            Filter::Tapped => o.flags.has(Flag::Tapped),
            // See CR 508.1k: "Each chosen creature still controlled by the active player
            // becomes an attacking creature." See CR 508.4: creatures put onto the
            // battlefield attacking "remain attacking creatures until they're removed
            // from combat or the combat phase ends".
            // See CR 506.4: a creature removed from combat "stops being an attacking,
            // blocking, blocked, and/or unblocked creature."
            Filter::Attacking => o.is_attacking(),
            Filter::Unblocked => unblocked(s, o),
            // See CR 509.1g: a creature declared as a blocker "remains a blocking creature
            // until it's removed from combat or the combat phase ends".
            Filter::Blocking => o.is_blocking(),
            // See CR 509.1h: "A creature remains blocked even if all the creatures blocking it
            // are removed from combat."
            Filter::Blocked => o.is_blocked(),
            Filter::DealtDamageThisTurn => s.was_damaged(slot),
            Filter::AttackedThisTurn => s.tracked(crate::trackers::Tracker::AttackedThisTurn, slot),
            Filter::AttackedThisCombat => s.attacked_this_combat(slot),
            Filter::EnteredThisTurn => s.tracked(crate::trackers::Tracker::EnteredThisTurn, slot),
            Filter::WithCounter(Some(kind)) => !s.counters_of(slot, kind).is_zero(),
            Filter::WithCounter(None) => s.counters(slot).any(),
            Filter::Token => o.is_token(),
            // See CR 903.3d: "If an effect refers to a commander in a specific zone, it refers
            // to a card in that zone that is a commander." The candidates are already the
            // zone's, so this asks only whether the card is one. False without a test in a
            // layout with no command zone.
            Filter::Commander => s.is_commander(slot),
            // A face-down permanent's name is the empty string, which no card names.
            Filter::Named(name) => s.permanent_name(t, slot) == name,
            // Its copiable mana cost, which a face with no mana cost lacks (see CR 202.1b).
            Filter::ManaCostIs(costs) => mana_cost_is(s, t, slot, costs),
            Filter::ManaCostHasX => mana_cost_has_x(s, t, slot),
            // Only a resolution names the other objects or chooses a name, and its interpreter
            // reads them itself (`vellum_rules`' `Scene::passing`): here there is no object
            // or name to compare with.
            Filter::SameNameAs(_)
            | Filter::OneOf(_)
            | Filter::AttachedTo(_)
            | Filter::Chosen(ChosenKind::CardName) => false,
            Filter::InZone(zone) => o.zone == zone,
            // The filters of a few mechanics are read out of line too, so the common ones'
            // match stays as small as it was.
            Filter::Not(_)
            | Filter::All(_)
            | Filter::AnyOf(_)
            | Filter::Stat { .. }
            | Filter::GreatestOfController(..)
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::Modal
            | Filter::Historic
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Chosen(_)
            | Filter::Targets { .. }
            | Filter::SharesColorWithThis => combined(self, s, t, slot, you, words, u64::from(x)),
        }
    }
}

/// Whether the object in `slot` has a mana cost and it is one of `costs`
/// ([`Filter::ManaCostIs`]): its copiable one, so a copy has the cost of what it copies and a
/// face-down permanent, which has no mana cost (see CR 708.2a), has none of them, nor has a
/// copy made "except it has no mana cost". Out of line: few cards ask it, and it stays out of
/// the match every filter test runs.
#[inline(never)]
pub fn mana_cost_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    costs: &[vellum_card::ManaCost],
) -> bool {
    let face = s.definition(slot).face(t);
    face.has_mana_cost
        && costs.contains(&face.cost)
        && !(s.object(slot).flags.has(Flag::Copy) && copy_lacks_mana_cost(s, t, slot))
}

/// Whether the object in `slot` has {X} in its mana cost ([`Filter::ManaCostHasX`]), read of
/// its copiable mana cost as [`mana_cost_is`] reads it. A split card that is neither a spell nor a
/// permanent has the {X} of either half (see [CR 709.4b]): "The mana cost of a split card is the
/// combined mana costs of its two halves."
///
/// [CR 709.4b]: https://yawgatog.com/resources/magic-rules/#R7094b
#[cold]
#[inline(never)]
pub fn mana_cost_has_x<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let has_x = |face: &vellum_card::Face| face.has_mana_cost && face.cost.x > 0;
    let object = s.object(slot);
    let definition = t.def(object.card);
    if definition.shape.is_split()
        && !matches!(object.zone, Zone::Stack | Zone::Battlefield)
        && !object.face.is_face_down()
    {
        return has_x(definition.front()) || has_x(definition.face(FaceIx::BACK));
    }
    has_x(s.definition(slot).face(t))
        && !(s.object(slot).flags.has(Flag::Copy) && copy_lacks_mana_cost(s, t, slot))
}

/// Whether the copy in `slot` was made "except it has no mana cost"
/// ([`crate::query::Copiable::lacks_mana_cost`]). Out of line, so that a mana cost filter pays one
/// flag test for it.
#[cold]
#[inline(never)]
fn copy_lacks_mana_cost<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.copiable(slot).lacks_mana_cost(t)
}

/// The number a [`Filter::Stat`] compares with: its printed number, or else `x`, which the
/// filter's reader evaluated for it (the spell's X, the source's power or an amount), or the
/// tested object's own power, which `own_power` looks up. The base power of an object read by its
/// printed characteristics alone is its power, and [`combined`] reads any other's. A
/// negative number compares as one (see [CR 107.1b]): "If a calculation or comparison needs to
/// use a negative value, it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[inline]
pub(super) fn stat_value(value: StatValue, x: u32, own_power: impl FnOnce() -> i64) -> i64 {
    match value {
        StatValue::Number(n) => i64::from(n),
        StatValue::OwnPower | StatValue::BasePower => own_power(),
        StatValue::XPlus(n) => i64::from(x) + i64::from(n),
        StatValue::X | StatValue::SourcePower | StatValue::Amount(_) => i64::from(x),
    }
}

/// Tests a card that a wish could bring in. No zone effects or status apply here
/// (see [CR 400.11c]). A split card has the combined printed characteristics of both
/// halves (see [CR 709.4]), while a double-faced card has its front face (see [CR 712.6a]).
///
/// [CR 400.11c]: https://yawgatog.com/resources/magic-rules/#R40011c
/// [CR 709.4]: https://yawgatog.com/resources/magic-rules/#R7094
/// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
pub fn matches_outside(filter: &Filter, card: &CardDef, owner: Seat, words: &Words, x: u8) -> bool {
    let back = card.shape.is_split().then(|| card.face(FaceIx::BACK));
    matches_printed(filter, card.front(), back, owner, words, u32::from(x), 0)
}

/// Tests the face of a card that a player would cast, with `x_paid` as the value of X in its
/// mana cost, as a permission to cast "a spell with mana value 2 or less" reads it. Only the
/// printed characteristics of that face count: no effect or status applies.
pub fn matches_cast_face(
    filter: &Filter,
    face: &Face,
    owner: Seat,
    words: &Words,
    x_paid: u8,
) -> bool {
    matches_printed(filter, face, None, owner, words, 0, x_paid)
}

/// Tests printed characteristics: of `front`, joined with those of `back` where both halves
/// of a split card count. `x` is the value a filter's X reads, and `x_paid` the value of X in
/// the mana cost.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn matches_printed(
    filter: &Filter,
    front: &Face,
    back: Option<&Face>,
    owner: Seat,
    words: &Words,
    x: u32,
    x_paid: u8,
) -> bool {
    let mana_value = || {
        front
            .cost
            .mana_value_with_x(u64::from(x_paid))
            .saturating_add(back.map_or(0, |f| f.cost.mana_value_with_x(0)))
    };
    let keywords = || {
        front
            .keywords
            .union(back.map_or(Keywords::NONE, |f| f.keywords))
    };
    let printed_colors =
        || keywords().define_colors(front.colors.union(back.map_or(Colors::NONE, |f| f.colors)));
    let passes =
        |subfilter: &Filter| matches_printed(subfilter, front, back, owner, words, x, x_paid);
    match *filter {
        // A card read on its own has no controller but its owner.
        Filter::Any | Filter::OwnedByController => true,
        Filter::Types(types) => {
            front.types.intersects(types) || back.is_some_and(|f| f.types.intersects(types))
        }
        Filter::Supertypes(types) => {
            front.supertypes.intersects(types)
                || back.is_some_and(|f| f.supertypes.intersects(types))
        }
        Filter::SubtypeWord(word) => {
            let subtype = word.read(words);
            front.subtypes.read(&Words::NONE).contains(subtype)
                || back.is_some_and(|f| f.subtypes.read(&Words::NONE).contains(subtype))
        }
        Filter::Keywords(wanted) => keywords().matches(wanted),
        Filter::ColorWords(colors) => {
            let colors = colors.read(words);
            printed_colors().intersects(colors)
        }
        Filter::Colorless | Filter::Colored => {
            printed_colors().is_empty() == matches!(filter, Filter::Colorless)
        }
        Filter::Multicolored => {
            printed_colors().is_multicolored()
        }
        // X is the colors of the spell the filter is part of (see CR 702.78a).
        Filter::SharesColorWithThis => {
            u32::from(printed_colors().0) & x != 0
        }
        Filter::Whose(players) | Filter::Owned(players) => is_for(players, owner, owner),
        Filter::Stat { stat, cmp, value } => {
            let have = match stat {
                Stat::ManaValue => i64::try_from(mana_value()).unwrap_or(i64::MAX),
                Stat::Power => i64::from(front.power.unwrap_or(0)),
                Stat::Toughness => i64::from(front.toughness.unwrap_or(0)),
            };
            let power = || i64::from(front.power.unwrap_or(0));
            cmp.holds_wide(have, stat_value(value, x, power))
        }
        // A split card's mana cost is its two halves' together (see CR 709.4b), which is never
        // one cost of a list such as {0} and {1}, so only a card of one face is compared.
        Filter::ManaCostIs(costs) => {
            back.is_none() && front.has_mana_cost && costs.contains(&front.cost)
        }
        // A split card has the {X} of either half (see CR 709.4b).
        Filter::ManaCostHasX => {
            front.has_mana_cost && front.cost.x > 0
                || back.is_some_and(|f| f.has_mana_cost && f.cost.x > 0)
        }
        Filter::HasFlashback => combined::prints_flashback(front),
        Filter::HasDisguise => combined::prints_disguise(front),
        Filter::Modal => combined::is_modal(front) || back.is_some_and(combined::is_modal),
        Filter::NoAbilities => no_abilities::prints_none(front) && back.is_none_or(no_abilities::prints_none),
        Filter::HasActivatedAbility => {
            activated::prints_one(front) || back.is_some_and(activated::prints_one)
        }
        Filter::Historic => {
            combined::prints_historic(front) || back.is_some_and(combined::prints_historic)
        }
        Filter::Named(name) => front.name == name || back.is_some_and(|f| f.name == name),
        Filter::Not(f) => !passes(f),
        Filter::All(fs) => fs.iter().all(passes),
        Filter::AnyOf(fs) => fs.iter().any(passes),
        Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::AttackedThisCombat
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::SharesCreatureTypeWithThis
        // A card that is no spell on the stack targets nothing.
        | Filter::Targets { .. }
        | Filter::InZone(_) => false,
    }
}

/// The X a reader passes a filter that asks what a spell targets ([`Filter::Targets`]): the
/// slot of the filter's source, plus one, so that an X of 0 names no source.
#[inline]
pub fn source_as_x<S: crate::ids::SlotId>(source: S) -> u32 {
    u32::try_from(source.index() + 1).expect("a slot fits in 32 bits")
}

/// The value of X that [`Filter::CrewedOrSaddledThisThisTurn`] reads as "it", the source of the
/// ability it is part of: [`source_as_x`] with the incarnation's low byte above it, so that a
/// source that has left still names the creatures that saddled it, and one that returned to the
/// same slot names none of them (see CR 400.7).
#[inline]
pub fn object_as_x<L: Layout>(source: crate::object::ObjectRef<L>) -> u32 {
    crate::memos::Link::to(source).as_x()
}

/// Whether the engine reads `players` where no spell or ability is resolving: in a filter, a
/// trigger or a rule a static ability changes. It reads "you", "each opponent" and "each
/// player", which a player and the reader's controller settle. The rest need a resolution
/// (a target, "that player") or an object to ask (its controller, its owner), and are read by
/// the interpreter alone; a game's card table is built only from cards that say none of them
/// here ([`crate::table::TableError::Players`], [`crate::listener::Unmatched::Whose`]).
#[inline]
pub const fn reads(players: &Players) -> bool {
    matches!(
        players,
        Players::You | Players::EachOpponent | Players::EachPlayer
    )
}

/// Whether the player who controls the object in `slot` owns it ([`Filter::OwnedByController`]; see
/// CR 108.3: "The owner of a card in the game is the player who started the game with it in their
/// deck."). Only a permanent or a spell has a controller to compare, and an object with no owner
/// counts as owned.
#[cold]
#[inline(never)]
fn owned_by_controller<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let o = s.object(slot);
    let controller = if o.on_battlefield() {
        s.derived(slot).controller
    } else if o.zone == Zone::Stack {
        o.base_controller
    } else {
        return true;
    };
    o.owner.is_none_or(|owner| owner == controller)
}

/// Whether one of `players` owns the object in `slot`, or shares the zone it is in.
#[inline]
fn owned<L: Layout>(s: &State<L>, slot: L::Slot, players: &Players, you: Seat, x: u32) -> bool {
    let owner = s.object(slot).owner;
    owner.is_some_and(|owner| is_for_x(players, owner, you, x))
        || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
}

/// Whether `players` owns the object in `slot` in a game whose players share a library and a
/// graveyard: a card there is each player's. Out of line, so the per-player tests of
/// [`Filter::Owned`] and [`Filter::Whose`] stay as small as they were.
#[cold]
#[inline(never)]
fn owned_by_all<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    crate::state::is_shared(s.object(slot).zone) && s.seated().any(|p| is_for_x(players, p, you, x))
}

/// [`is_for`] for a filter's [`Filter::Whose`] or [`Filter::Owned`], which also reads
/// [`Players::Chosen`] against the chosen player's seat passed as `x` ([`crate::chosen::ChosenValue::x`]).
#[inline]
fn is_for_x(players: &Players, player: Seat, you: Seat, x: u32) -> bool {
    if let Players::Chosen | Players::DefendingPlayer = players {
        x.checked_sub(1)
            .is_some_and(|seat| u32::from(player.get()) == seat)
    } else {
        is_for(players, player, you)
    }
}

/// Whether `player` is one of the players `players` names, read for `you`. Every reading of
/// a [`Players`] outside a resolution comes here: the controller or owner of an object
/// ([`Filter::Whose`]), a player a target may choose, the player of a trigger's event and a
/// player a rule is changed for.
///
/// # Panics
///
/// For players [`reads`] refuses, which nothing in a game's table says here.
#[inline]
pub fn is_for(players: &Players, player: Seat, you: Seat) -> bool {
    match players {
        // See CR 109.5: "The words 'you' and 'your' on an object refer to the object's
        // controller".
        Players::You => player == you,
        Players::EachOpponent => is_an_opponent(player, you),
        // See CR 102.1: "A player is one of the people in the game."
        Players::EachPlayer => true,
        Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::Unable
        | Players::Unpaid
        | Players::DealtCombatDamageByThisThisTurn
        | Players::OpponentsWhoAttackedYou
        | Players::EachOther(_) => {
            unreachable!("the card table refuses these players outside a resolution")
        }
    }
}

/// Whether every filter of a card names only players the engine reads there ([`reads`]):
/// the filters of its targets, triggers, conditions and effect data, at any depth.
pub(crate) fn reads_players_of(def: &CardDef) -> bool {
    let mut read = true;
    let mut bound_casting_player = false;
    def.filters(&mut |filter| {
        // The walk visits this comparison before its amount. The supported land count
        // contains one controller filter, which the casting rule reads for the caster.
        if let Filter::Stat {
            cmp: Comparison::MoreThan,
            value: StatValue::Amount(amount),
            ..
        } = filter
        {
            bound_casting_player = amount.counts_casters_lands();
        } else if let Filter::AttackingPlayer(players) = filter {
            read &= reads(players);
        } else if let Filter::Whose(players) | Filter::Owned(players) = filter {
            read &= std::mem::take(&mut bound_casting_player)
                || reads(players)
                || matches!(
                    players,
                    Players::Chosen
                        | Players::DefendingPlayer
                        // The card's own checks let only a resolving instruction's set say it.
                        | Players::DealtCombatDamageByThisThisTurn
                );
        }
    });
    read
}

/// Whether `filter` is itself a comparison "equal to" an amount ([`StatValue::Amount`]), as
/// Chalice of the Void's cast trigger says, which only the cast-trigger matcher and a search
/// evaluate.
const fn equals_amount(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Stat {
            cmp: Comparison::Equal,
            value: StatValue::Amount(_),
            ..
        }
    )
}

/// How many [`Filter::Stat`] terms "equal to" an amount ([`equals_amount`]) appear directly in `filter`'s boolean structure,
/// without descending into an amount or object expression inside it.
fn direct_equals_amount(filter: &Filter) -> usize {
    match filter {
        Filter::Stat { .. } => usize::from(equals_amount(filter)),
        Filter::Not(inner) => direct_equals_amount(inner),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().map(direct_equals_amount).sum()
        }
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::AttackedThisCombat
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Chosen(_)
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::Modal
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_) => 0,
    }
}

/// [`Players::EachOpponent`]: whether `player` is one of `you`'s opponents ([CR 102.2]): "In a
/// two-player game, a player's opponent is the other player."
///
/// The one place that entry is read, and [`crate::State::opponents_of`] is the set it tests. With
/// more players and no teams every other player is an opponent, as written here. Between teams,
/// "the player's opponents are all players not on their team" (see [CR 102.3]): this function changes
/// then, and no card does.
///
/// [CR 102.2]: https://yawgatog.com/resources/magic-rules/#R1022
/// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
#[inline]
pub fn is_an_opponent(player: Seat, you: Seat) -> bool {
    player != you
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_is_among_the_players_named_for_you() {
        let (you, other) = (Seat::P0, Seat::P1);
        assert!(is_for(&Players::You, you, you));
        assert!(!is_for(&Players::You, other, you));
        assert!(is_for(&Players::EachOpponent, other, you));
        assert!(!is_for(&Players::EachOpponent, you, you));
        assert!(is_for(&Players::EachPlayer, you, you));
        assert!(is_for(&Players::EachPlayer, other, you));
    }
}
