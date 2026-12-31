//! Whether a source has the quality that a protection names ([`Protection::From`] and the
//! others that the layer results have no bit for).
//!
//! Implements: CR 702.16k

use vellum_card::{
    ChosenKind, Colors, Filter, Objects, Players, Protection, Stat, StatValue, Supertypes, Types,
    Words, Zone,
};

use super::Source;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::parity_holds;
use vellum_kernel::query::face_mana_value;
use vellum_kernel::subtypes::GameSubtypes;

/// What a source is where protection asks: a permanent after the layers, a spell on the stack or
/// about to go there, a card elsewhere, or a permanent that has left, as it last was.
#[derive(Clone, Copy)]
pub(super) struct Qualities<L: Layout> {
    source: Source<L>,
    types: Types,
    supertypes: Supertypes,
    subtypes: GameSubtypes,
    colors: Colors,
    mana_value: u64,
    /// Whose object it is ([CR 702.16k]): "protection from each object that player controls and
    /// protection from each object that player owns not controlled by another player". Of a spell
    /// or ability that targets, the player who controls it.
    ///
    /// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
    player: Option<Seat>,
    is_spell: bool,
    is_permanent: bool,
    cast_this_turn: bool,
}

/// Who reads the words of a protection, and the permanent whose chosen values it names.
#[derive(Clone, Copy)]
pub(super) struct Reader<L: Layout> {
    pub(super) you: Seat,
    pub(super) words: Words,
    /// The value that the effect giving it settled on, read before what the permanent chose.
    pub(super) settled: Option<ChosenValue<L>>,
    /// The permanent with the protection, or none for a player's.
    pub(super) on: Option<L::Slot>,
    /// The colors that it lost protection from since, which this protection no longer gives
    /// ([`vellum_kernel::effects::LayerChange::LoseProtectionFrom`]).
    pub(super) except: Colors,
    /// The permanent whose static ability gives it, if one does.
    pub(super) giver: Option<L::Slot>,
}

impl<L: Layout> Reader<L> {
    /// The value of `kind` that the effect giving the protection settled on, or else that the
    /// permanent giving it chose.
    pub(super) fn chosen(&self, s: &State<L>, kind: ChosenKind) -> Option<ChosenValue<L>> {
        (self.settled)
            .filter(|value| value.kind() == kind)
            .or_else(|| s.chosen_of(self.giver?, kind))
    }

    /// The card name the effect giving the protection settled on, or else each that the
    /// permanent giving it chose.
    fn card_names<'a>(
        &self,
        s: &'a State<L>,
        t: &'a GameTable,
    ) -> impl Iterator<Item = &'static str> + 'a {
        let settled = (self.settled)
            .filter(|value| value.kind() == ChosenKind::CardName)
            .and_then(|value| value.card_name(t));
        let giver = self.giver.filter(|_| settled.is_none());
        settled
            .into_iter()
            .chain((giver.into_iter()).flat_map(move |giver| s.card_names_chosen(t, giver)))
    }
}

impl<L: Layout> Source<L> {
    /// Its mana value as it is, or for a spell whose stack entry doesn't say its X
    /// ([`Source::x`]), the one that this X gives it (see CR 202.3e).
    fn mana_value(self, s: &State<L>, t: &GameTable) -> u64 {
        let Some((x, spell)) = self.x.zip(s.spell(s.object_ref(self.slot))) else {
            return s.mana_value(t, self.slot);
        };
        let (card, face) = match s.spell_entry(spell) {
            Some(entry) => (entry.card(), entry.face()),
            None => s.definition(self.slot).record(t),
        };
        face_mana_value(t.def(card), face, x)
    }

    /// Read the name only for protection that specifies a name (see [CR 702.16a]). A spell
    /// has the name of the face being cast. For a source that has left its zone, "the effect
    /// uses the object’s last known information" (see [CR 608.2h]).
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn has_name(self, s: &State<L>, t: &GameTable, name: &str) -> bool {
        if let Some(face) = self.face {
            let spell = s.copiable(self.slot).turned(t, face);
            return s.names_as_spell(t, self.slot, spell).contains(&Some(name));
        }
        if let Some(object) = self.object
            && !s.is_current(object)
            && let Some(known) = s.last_known(object)
        {
            return known.names(t).include(name);
        }
        s.has_name(t, self.slot, name)
    }
}

impl<L: Layout> Qualities<L> {
    pub(super) fn of(s: &State<L>, t: &GameTable, source: Source<L>) -> Self {
        let slot = source.slot;
        let is_spell = source.is_spell(s);
        let cast_this_turn = source.is_permanent_cast_this_turn(s);
        if let Some(face) = source.face {
            let spell = s.spell_characteristics(t, slot, face);
            return Qualities {
                source,
                types: spell.types,
                supertypes: spell.supertypes,
                subtypes: spell.subtypes,
                colors: spell.colors,
                mana_value: face_mana_value(
                    t.def(s.definition(slot).record(t).0),
                    face,
                    source.x.unwrap_or(0),
                ),
                player: source.player.or_else(|| s.controller_or_owner(slot)),
                is_spell,
                is_permanent: false,
                cast_this_turn,
            };
        }
        let left = source.object.filter(|&object| !s.is_current(object));
        if let Some(known) = left.and_then(|object| s.last_known(object)) {
            let row = known.derived;
            return Qualities {
                source,
                types: row.types,
                supertypes: row.supertypes,
                subtypes: row.subtypes,
                colors: if source.colorless {
                    Colors::NONE
                } else {
                    row.colors
                },
                // As it last was: a copy has the mana value of what it copied, whatever its card,
                // and a spell that of its face and X.
                mana_value: known.mana_value.to_u64(),
                player: source.player.or(Some(row.controller)),
                is_spell: false,
                is_permanent: known.was_permanent(),
                cast_this_turn,
            };
        }
        Qualities {
            source,
            types: s.types(t, slot),
            supertypes: s.supertypes(t, slot),
            subtypes: s.subtypes_now(t, slot),
            colors: source.colors(s, t),
            mana_value: source.mana_value(s, t),
            player: source.player.or_else(|| s.controller_or_owner(slot)),
            is_spell,
            is_permanent: s.permanent_at(slot).is_some(),
            cast_this_turn,
        }
    }

    /// Whether `from`, read by `reader`, is protection from this source.
    pub(super) fn are_in(
        &self,
        s: &State<L>,
        t: &GameTable,
        from: Protection,
        reader: &Reader<L>,
    ) -> bool {
        match from {
            Protection::ColorWords(colors) => self.has_one_of(colors.read(&reader.words), reader),
            Protection::ChosenName => reader
                .card_names(s, t)
                .any(|name| self.source.has_name(s, t, name)),
            Protection::ChosenColor => {
                matches!(reader.chosen(s, ChosenKind::Color), Some(ChosenValue::Color(color)) if self.has_one_of(color, reader))
            }
            // A resolving effect settles it to colors or colorless as it begins
            // ([`crate::continuous`]'s `settled_protection`), and no static ability has it.
            Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::SourceChosenColor => false,
            Protection::OutsideCommanderIdentity => {
                self.has_one_of(s.colors_outside_commander_identity(t, reader.you), reader)
            }
            Protection::From(filter) => self.pass(s, t, filter, reader),
            Protection::PermanentsCastThisTurn => self.cast_this_turn,
            Protection::ColorsOf(objects) => {
                self.has_one_of(colors_among(s, t, *objects, reader), reader)
            }
            Protection::CardTypesOf(objects) => {
                self.types.intersects(types_among(s, t, *objects, reader))
            }
            Protection::ManaValuesOf(objects) => {
                has_mana_value_among(s, t, *objects, reader, self.mana_value)
            }
            Protection::Sparing(from, _) => self.are_in(s, t, *from, reader),
        }
    }

    /// Whether the source has one of `colors` that the permanent has not lost protection from.
    fn has_one_of(&self, colors: Colors, reader: &Reader<L>) -> bool {
        self.colors.intersects(colors.minus(reader.except))
    }

    /// Whether the source passes `filter`, one of [`Filter::is_source_quality`], which the card
    /// table asks of every protection. Any other passes nothing.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the card table refuses protection from any other filter"
    )]
    fn pass(&self, s: &State<L>, t: &GameTable, filter: &Filter, reader: &Reader<L>) -> bool {
        match *filter {
            Filter::Any => true,
            Filter::Types(types) => self.types.intersects(types),
            Filter::Supertypes(supertypes) => self.supertypes.intersects(supertypes),
            // A creature type is had by permanents and cards, and a changeling has every one (see
            // CR 702.73a).
            Filter::SubtypeWord(word) => {
                (self.subtypes).contains(t.subtypes(), word.read(&reader.words))
            }
            Filter::ColorWords(colors) => self.colors.intersects(colors.read(&reader.words)),
            Filter::Colorless => self.colors.is_empty(),
            Filter::Colored => !self.colors.is_empty(),
            Filter::Multicolored => self.colors.is_multicolored(),
            Filter::CreatureTypeCountAtLeast(n) => {
                self.subtypes.has_creature_types(t.subtypes(), n)
            }
            Filter::InZone(Zone::Stack) => self.is_spell,
            // See CR 110.1: "A permanent is a card or token on the battlefield."
            Filter::InZone(Zone::Battlefield) => self.is_permanent,
            Filter::WithCounter(Some(kind)) => self.source.is_permanent_with(s, kind),
            Filter::Whose(players) => self.is_of(s, players, reader),
            Filter::RingBearer(players) => {
                self.source.is_ring_bearer(s) && self.is_of(s, players, reader)
            }
            Filter::Chosen(kind @ (ChosenKind::CardType | ChosenKind::CreatureType)) => reader
                .chosen(s, kind)
                .is_some_and(|value| value.is_of(t, self.types, self.colors, self.subtypes)),
            // "Protection from each mana value of the chosen quality".
            Filter::Chosen(ChosenKind::Parity) => (reader.chosen(s, ChosenKind::Parity))
                .is_some_and(|value| value.is_parity_of(self.mana_value)),
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp,
                value: StatValue::Number(n),
            } => {
                let have = i64::try_from(self.mana_value).unwrap_or(i64::MAX);
                cmp.holds_wide(have, n.into())
            }
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp,
                value: value @ (StatValue::Odd | StatValue::Even),
            } => {
                let have = i64::try_from(self.mana_value % 2).expect("0 or 1");
                parity_holds(have, cmp, value)
            }
            Filter::Not(Filter::ChosenNumberIs(stats)) => {
                let Some(ChosenValue::Number(chosen)) = reader.chosen(s, ChosenKind::ANY_NUMBER)
                else {
                    return false;
                };
                !stats.iter().any(|&stat| match stat {
                    Stat::ManaValue => self.mana_value == u64::from(chosen),
                    Stat::Power
                    | Stat::Toughness
                    | Stat::PowerPlusToughness
                    | Stat::BasePower
                    | Stat::BaseToughness
                    | Stat::PowerParity => false,
                })
            }
            Filter::ChosenNumberIs(stats) => {
                let Some(ChosenValue::Number(chosen)) = reader.chosen(s, ChosenKind::ANY_NUMBER)
                else {
                    return false;
                };
                stats.iter().any(|&stat| match stat {
                    Stat::ManaValue => self.mana_value == u64::from(chosen),
                    Stat::Power
                    | Stat::Toughness
                    | Stat::PowerPlusToughness
                    | Stat::BasePower
                    | Stat::BaseToughness
                    | Stat::PowerParity => false,
                })
            }
            Filter::Not(filter) => !self.pass(s, t, filter, reader),
            Filter::All(filters) => filters.iter().all(|f| self.pass(s, t, f, reader)),
            Filter::AnyOf(filters) => filters.iter().any(|f| self.pass(s, t, f, reader)),
            _ => false,
        }
    }

    fn is_of(&self, s: &State<L>, players: &Players, reader: &Reader<L>) -> bool {
        self.player
            .is_some_and(|player| names(s, players, player, reader))
    }
}

/// Whether `players`, read by `reader`, names `player`: "your opponents", "the chosen player" or
/// "that player".
fn names<L: Layout>(s: &State<L>, players: &Players, player: Seat, reader: &Reader<L>) -> bool {
    // A resolving effect settled the player it targeted or was carried out for, as a choice, when it
    // began.
    if let Players::Chosen | Players::Target(_) | Players::ThatPlayer = players {
        matches!(reader.chosen(s, ChosenKind::Player), Some(ChosenValue::Player(chosen)) if chosen == player)
    } else {
        s.is_for(players, player, reader.you)
    }
}

/// Whether one of the permanents that `objects`, read by `reader`, accepts has the mana value
/// `value` now (see [CR 611.3a]): "A continuous effect generated by a static ability isn’t
/// “locked in”; it applies at any given moment to whatever its text indicates."
///
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
fn has_mana_value_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Objects,
    reader: &Reader<L>,
    value: u64,
) -> bool {
    among(s, t, objects, reader).any(|slot| s.mana_value(t, slot) == value)
}

/// The permanents that `objects`, read by `reader`, accepts.
pub(super) fn among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Objects,
    reader: &Reader<L>,
) -> impl Iterator<Item = L::Slot> {
    // The card table refuses any other set.
    let filter = if let Objects::All { filter, .. } = objects {
        Some(filter)
    } else {
        None
    };
    (s.battlefield().iter().copied()).filter(move |&slot| {
        filter.is_some_and(|filter| filter.matches(s, t, slot, reader.you, &reader.words))
    })
}

/// Whether `from`, read by `reader`, is protection from what `player` controls and has no object
/// to read a quality from: an emblem's ability, or a copy of a spell that is not on the stack yet.
/// Protection from everything asks for none (see [CR 702.16j]): "Such a permanent or player can’t
/// be targeted by spells or abilities". Protection from a player asks who controls it.
///
/// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
pub(super) fn is_from_player<L: Layout>(
    s: &State<L>,
    from: Protection,
    player: Seat,
    reader: &Reader<L>,
) -> bool {
    match from.sparing().0 {
        Protection::From(Filter::Any) => true,
        Protection::From(Filter::Whose(players)) => names(s, players, player, reader),
        Protection::From(_)
        | Protection::ColorWords(_)
        | Protection::ChosenColor
        | Protection::ChosenName
        | Protection::ColorlessOrChosenColor
        | Protection::ArtifactOrChosenColor
        | Protection::SourceChosenColor
        | Protection::OutsideCommanderIdentity
        | Protection::PermanentsCastThisTurn
        | Protection::ColorsOf(_)
        | Protection::CardTypesOf(_)
        | Protection::ManaValuesOf(_)
        | Protection::Sparing(..) => false,
    }
}

/// The colors of the permanents that `objects`, read by `reader`, accepts, or of the permanent with
/// the protection for [`Objects::Those`], as they are now
/// (see [CR 611.3a]): "A continuous effect generated by a static ability isn’t “locked in”; it applies
/// at any given moment to whatever its text indicates."
///
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
pub(super) fn colors_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Objects,
    reader: &Reader<L>,
) -> Colors {
    if objects == Objects::Those {
        return reader.on.map_or(Colors::NONE, |on| s.colors(t, on));
    }
    // The card table refuses any other set in a static ability, and a resolving effect settles
    // the colors as it begins.
    let Objects::All { filter, .. } = objects else {
        return Colors::NONE;
    };
    (s.battlefield().iter())
        .filter(|&&slot| filter.matches(s, t, slot, reader.you, &reader.words))
        .fold(Colors::NONE, |colors, &slot| {
            colors.union(s.colors(t, slot))
        })
}

/// The card types of the cards in exile that an ability of the permanent that gives the protection
/// exiled (see [CR 607.2a]): "The second ability refers only to cards in the exile zone that were put
/// there as a result of an instruction to exile them in the first ability." A card with several
/// types has each, and several cards give the types of all (see CR 607.3). A token is not a card.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
pub(super) fn types_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Objects,
    reader: &Reader<L>,
) -> Types {
    // The card table refuses any other set, and a resolving effect that gives such protection.
    let (Objects::ExiledWithThis, Some(giver)) = (objects, reader.giver) else {
        return Types::NONE;
    };
    let cards = s
        .exiled_with(t, s.object_ref(giver))
        .filter(|card| !s.object(card).is_token());
    s.unstacked(cards)
        .fold(Types::NONE, |types, card| types.union(s.types(t, card)))
}
