//! "The greatest power among [objects]" and "the number of different [quality] among
//! [objects]": the two amounts read over a set of objects as a whole.
//!
//! Implements: CR 105.5, CR 305.6

use vellum_card::{
    BasicLandTypes, Colors, CostAction, Filter, Keywords, Objects, Players, Quality, Stat, Types,
    Zone,
};
use vellum_kernel::Number as _;

use super::super::{Known, Scene, distinct};
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;
use crate::table::Capability;

impl<L: Layout> Scene<'_, L> {
    /// See [CR 201.2a]: "Two or more objects have the same name if they have at least
    /// one name in common". Test each name separately, even on a two-name object.
    /// A stack of identical tokens contributes every token once to each of its names.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    pub(in crate::interpret::scene) fn share_name_at_least(
        &self,
        among: Objects,
        count: u8,
    ) -> bool {
        let objects = self.objects(among);
        let enough = |same| self.s.each_token(same).count().to_i64() >= i64::from(count);
        // Those with the names of all cards of a kind share one of those.
        self.t.can(Capability::AddsAllNames)
            && enough(objects.filter(|slot| self.s.names_of(self.t, slot).has_all_of_a_kind()))
            || objects.any(|slot| {
                (self.s.names_of(self.t, slot).own()).any(|name| {
                    enough(objects.filter(|other| self.s.has_name(self.t, other, name)))
                })
            })
    }

    /// The number of creatures that convoked this spell or permanent (see CR 702.51a), those that
    /// have left the battlefield since among them, by Knight-Errant's ruling: "It doesn't matter
    /// if the creatures that convoked Knight-Errant of Eos are still on the battlefield or not as
    /// the enters-the-battlefield ability is resolving." The enters ability of a permanent that
    /// has left carries the number (`stack::trigger`'s `entered`; see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn convokers(&self) -> i64 {
        match self.source() {
            Some(this) => self.s.convoked_by(this.slot).to_i64(),
            None => self.subject.info.amount.to_i64(),
        }
    }

    /// The number of colors among the permanents you control now and the spells you cast this turn,
    /// each as it became cast ([`vellum_card::Amount::PermanentAndSpellColorsThisTurn`]). A color
    /// that both have counts once (see CR 105.2).
    #[cold]
    #[inline(never)]
    pub(super) fn permanent_and_spell_colors(&self) -> i64 {
        const YOURS: Objects = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::You),
        };
        let cast = self.s.colors_cast(self.you());
        let colors = (self.objects(YOURS))
            .one_per_stack()
            .fold(cast, |colors, slot| {
                colors.union(self.s.colors(self.t, slot))
            });
        super::color_count(colors)
    }

    /// "The greatest mana value among your commanders" (see CR 903.3): the largest current mana
    /// value among the commanders `players` own in any zone, both partners included, and even
    /// while another player controls one. Zero if they have no commander.
    pub(super) fn greatest_commander_mana_value(&self, players: Players) -> i64 {
        let greatest = self
            .players(players)
            .in_seat_order()
            .map(|player| {
                self.s
                    .commanders_of(player)
                    .one_per_stack()
                    .fold(0u64, |best, card| {
                        best.max(self.s.mana_value(self.t, self.s.permanent_of(card)))
                    })
            })
            .max()
            .unwrap_or(0);
        i64::try_from(greatest).unwrap_or(i64::MAX)
    }

    /// "The greatest [stat] among [objects]" ([`vellum_card::Amount::Greatest`]): the largest
    /// of the objects' current values, and 0 with no object. A negative power is read as it is
    /// and becomes 0 only where the amount sizes an effect (see CR 107.1b): "If a calculation
    /// that would determine the result of an effect yields a negative number, zero is used
    /// instead". A target the effect has already moved, or an attacker of the
    /// ability's batch that has left, is read as it last was (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn greatest(&self, stat: Stat, objects: Objects) -> i64 {
        if objects == Objects::Sacrificed
            && matches!(stat, Stat::Power | Stat::Toughness | Stat::ManaValue)
        {
            return self.greatest_sacrificed(stat);
        }
        let here = self.objects(objects).max(|slot| self.stat_of(stat, slot));
        let moved = self.moved(objects).map(|known| known_stat(stat, known));
        let revealed = self.revealed_mana_values(stat, objects);
        here.into_iter()
            .chain(moved)
            .chain(revealed)
            .chain(self.gone_attackers_stats(stat, objects))
            .max()
            .unwrap_or(0)
    }

    /// "The least [stat] among [objects]" ([`vellum_card::Amount::Least`]): the smallest of the
    /// objects' current values, read as [`Scene::greatest`] reads the largest. Of a power of -1
    /// and one of 0, -1 is the least.
    #[cold]
    #[inline(never)]
    pub(super) fn least(&self, stat: Stat, objects: Objects) -> i64 {
        let here = self.objects(objects).min(|slot| self.stat_of(stat, slot));
        let moved = self.moved(objects).map(|known| known_stat(stat, known));
        let revealed = self.revealed_mana_values(stat, objects);
        here.into_iter()
            .chain(moved)
            .chain(revealed)
            .chain(self.gone_attackers_stats(stat, objects))
            .min()
            .unwrap_or(0)
    }

    /// The mana values of the discards among `objects` that were revealed into a library (see
    /// CR 701.9c). A card put there without being revealed has no value and is not kept. Nothing
    /// for another stat.
    fn revealed_mana_values(&self, stat: Stat, objects: Objects) -> impl Iterator<Item = i64> {
        (matches!(stat, Stat::ManaValue).then(|| self.revealed_discards(objects)))
            .into_iter()
            .flatten()
            .map(|(_, card)| {
                let mana = card.mana_cost(self.t).mana_value_with_x(0);
                i64::try_from(mana).unwrap_or(i64::MAX)
            })
    }

    /// The `stat` of the object in `slot` now.
    fn stat_of(&self, stat: Stat, slot: L::Slot) -> i64 {
        match stat {
            Stat::Power => self.s.power(self.t, slot).to_i64(),
            Stat::Toughness => self.s.toughness(self.t, slot).to_i64(),
            Stat::ManaValue
            | Stat::PowerPlusToughness
            | Stat::BasePower
            | Stat::BaseToughness
            | Stat::PowerParity => self.s.filter_stat(self.t, slot, stat),
        }
    }

    /// What this permanent devoured as it entered, by the number that `remembered` reads of it (see
    /// CR 702.82b): "“It devoured” means “sacrificed as a result of its devour ability as it entered
    /// the battlefield.”" The enters ability of a permanent that has left carries the number
    /// (`stack::trigger`'s `entered`; see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn devoured(&self, remembered: fn(&State<L>, L::Slot) -> L::Count) -> i64 {
        match self.source() {
            Some(this) => remembered(self.s, this.slot).to_i64(),
            None => self.subject.info.amount.to_i64(),
        }
    }

    /// "The greatest number of [objects] that have a creature type in common"
    /// ([`vellum_card::Amount::GreatestSharingCreatureType`]): of the creature types the game's
    /// cards name, the one the most objects have. An object with every creature type has each of
    /// them, and also those no card names (see CR 702.73a), so such objects always share one. A
    /// type no card names that an effect gave another object may differ from the next object's,
    /// so it adds one object to them.
    #[cold]
    #[inline(never)]
    pub(super) fn greatest_sharing_creature_type(&self, objects: Objects) -> i64 {
        let slots = self.objects(objects);
        let sharing =
            |has: &dyn Fn(L::Slot) -> bool| self.s.each_token(slots.filter(has)).count().to_i64();
        let every = |slot| {
            self.s.object(slot).on_battlefield()
                && self.s.derived(slot).subtypes.every_creature_type()
        };
        let unnamed = slots.any(|slot| {
            self.s.object(slot).on_battlefield() && {
                let types = self.s.derived(slot).subtypes;
                types.unnamed_creature_type() && !types.every_creature_type()
            }
        });
        (self.t.subtypes().creature_types())
            .map(|(_, subtype)| sharing(&|slot| self.s.has_subtype(self.t, slot, subtype)))
            .fold(sharing(&every) + i64::from(unnamed), i64::max)
    }

    /// "The number of abilities from among [keywords] found among [objects]"
    /// ([`vellum_card::Amount::AbilitiesAmong`]). A "hexproof from [quality]" is found as hexproof
    /// (see CR 702.11e), which counts once.
    #[cold]
    #[inline(never)]
    pub(super) fn abilities_among(&self, listed: Keywords, objects: Objects) -> i64 {
        let mut had = self
            .objects(objects)
            .one_per_stack()
            .fold(Keywords::NONE, |had, slot| {
                had.union(self.s.keywords(self.t, slot))
            });
        if had.hexproof_from_quality() {
            had = had.union(Keywords::HEXPROOF);
        }
        (had.0 & listed.0).count_ones().into()
    }

    /// The different mana costs among those of `objects` that have one.
    fn different_mana_costs(&self, objects: Bitboard<L::Slot>) -> i64 {
        let costed = objects.filter(|slot| self.has_mana_cost(slot));
        let n = distinct::different_values::<L, _>(costed, |slot| {
            self.s.copiable(slot).mana_cost(self.t)
        });
        i64::try_from(n).unwrap_or(i64::MAX)
    }

    /// Whether the object in `slot` has a mana cost at all, as a land has none.
    #[allow(
        clippy::disallowed_methods,
        reason = "whether the face has a mana cost is printed on it"
    )]
    fn has_mana_cost(&self, slot: L::Slot) -> bool {
        let values = self.s.copiable(slot);
        values.face(self.t).has_mana_cost && !values.lacks_mana_cost(self.t)
    }

    /// "The number of different [quality] among [objects]" ([`vellum_card::Amount::Distinct`]):
    /// each value counted once, however many of the objects have it, the same in any order the
    /// objects are read.
    #[cold]
    #[inline(never)]
    pub(super) fn distinct(&self, quality: Quality, objects: Objects) -> i64 {
        // Counted when the cards arrived: one may have left since (see CR 608.2h).
        if quality == Quality::CardType
            && objects == Objects::TriggeredOn
            && self.subject.info.carries_group()
            && crate::stack::trigger::ability(self.t, &self.subject.of)
                .counts_card_types_of_the_batch()
        {
            return self.subject.info.amount.to_i64();
        }
        // The permanents a cost sacrificed have left, so each has the card types it last had (see
        // CR 608.2h), a token's included (see CR 110.1).
        if quality == Quality::CardType && objects == Objects::Paid(CostAction::Sacrifice) {
            let types = (self.s.each_carried(self.subject.info))
                .filter_map(|paid| self.s.last_known(paid))
                .fold(Types::NONE, |types, row| types.union(row.derived.types));
            return types.0.count_ones().into();
        }
        let slots = self.objects(objects);
        match quality {
            // See CR 300.1: count each card type once. Tokens contribute card types among
            // permanents (see CR 110.1), but not among cards (see CR 108.2).
            // See CR 110.4 for permanent types: the same count, cut to those six.
            Quality::CardType | Quality::PermanentType => {
                let types = slots
                    .filter(|slot| {
                        let object = self.s.object(slot);
                        !object.is_token()
                            || (quality == Quality::CardType && object.on_battlefield())
                    })
                    .one_per_stack()
                    .fold(Types::NONE, |types, slot| {
                        types.union(self.s.types(self.t, slot))
                    });
                let counted = if quality == Quality::PermanentType {
                    Types(types.0 & Types::PERMANENT.0)
                } else {
                    types
                };
                counted.0.count_ones().into()
            }
            // [CR 305.6]: "The basic land types are Plains, Island, Swamp, Mountain, and
            // Forest." Each object's current subtypes, so a Dryad Arbor is a Forest.
            //
            // [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
            Quality::BasicLandType => {
                let types = slots
                    .one_per_stack()
                    .fold(BasicLandTypes::NONE, |types, slot| {
                        (BasicLandTypes::SUBTYPES.into_iter())
                            .filter(|&(_, subtype)| self.s.has_subtype(self.t, slot, subtype))
                            .fold(types, |types, (basic, _)| types.union(basic))
                    });
                types.0.count_ones().into()
            }
            // See CR 205.3m. A changeling has every creature type, those the game's cards never
            // name included.
            Quality::CreatureType => {
                let types: Vec<_> = slots
                    .one_per_stack()
                    .sorted(|slot| slot)
                    .into_iter()
                    .map(|slot| vellum_kernel::filter::creature_types(self.s, self.t, slot))
                    .collect();
                if types.iter().any(|types| types.every_creature_type()) {
                    let every = vellum_card::Subtypes::every(Types::CREATURE.union(Types::KINDRED));
                    every.iter().count().try_into().unwrap_or(i64::MAX)
                } else {
                    let had = (self.t.subtypes().creature_types())
                        .filter(|&(n, _)| types.iter().any(|types| types.has_creature_type(n)));
                    // One more for a type that an effect gave and the game's cards never name.
                    let unnamed = types.iter().any(|types| types.unnamed_creature_type());
                    (had.count() + usize::from(unnamed))
                        .try_into()
                        .unwrap_or(i64::MAX)
                }
            }
            // See CR 205.3j. A changeling has creature types alone, so it adds none. Only the
            // types that the game's cards name can be on a permanent.
            Quality::PlaneswalkerType => {
                let slots = slots.one_per_stack().sorted(|slot| slot);
                let had = (self.t.subtypes().planeswalker_types()).filter(|&(_, subtype)| {
                    (slots.iter()).any(|&slot| self.s.has_subtype(self.t, slot, subtype))
                });
                had.count().try_into().unwrap_or(i64::MAX)
            }
            // See CR 105.1: the five colors; colorless is none.
            Quality::Color => {
                let colors = slots.one_per_stack().fold(Colors::NONE, |colors, slot| {
                    colors.union(self.s.colors(self.t, slot))
                });
                colors.0.count_ones().into()
            }
            // [CR 105.5]: "If an effect refers to a color pair, it means exactly two of the five
            // colors."
            //
            // [CR 105.5]: https://yawgatog.com/resources/magic-rules/#R1055
            Quality::ColorPair => {
                // One bit for each value the five colors of an object can have together.
                let pairs = slots.one_per_stack().fold(0u32, |pairs, slot| {
                    let colors = self.s.colors(self.t, slot).0;
                    if colors.count_ones() == 2 {
                        pairs | 1 << colors
                    } else {
                        pairs
                    }
                });
                pairs.count_ones().into()
            }
            Quality::Controller => {
                let n = distinct::different_values::<L, _>(slots, |slot| {
                    self.s.controller_or_owner(slot)
                });
                i64::try_from(n).unwrap_or(i64::MAX)
            }
            Quality::Power => {
                let n =
                    distinct::different_values::<L, _>(slots, |slot| self.s.power(self.t, slot));
                i64::try_from(n).unwrap_or(i64::MAX)
            }
            // Each mana value once (see [CR 202.3]): "The mana value of an object is a number equal to the total amount of
            // mana in its mana cost, regardless of color."
            //
            // [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
            Quality::ManaValue => {
                let n = distinct::different_values::<L, _>(slots, |slot| {
                    self.s.mana_value(self.t, slot)
                });
                i64::try_from(n).unwrap_or(i64::MAX)
            }
            // See [CR 202.1]: "A card's mana cost is indicated by mana symbols near the top of the
            // card." Each cost once, symbol for symbol, so {2}{B} and {1}{B}{B} are two. An
            // object with no mana cost is left out, one with a cost of {0} is not.
            //
            // [CR 202.1]: https://yawgatog.com/resources/magic-rules/#R2021
            Quality::ManaCost => self.different_mana_costs(slots),
            // See CR 608.2h: "if it's no longer in that zone ... the effect uses the object's
            // last known information."
            Quality::CounterKind if objects == Objects::This && slots.is_empty() => self
                .departed_this(|row| {
                    let kinds = (vellum_card::CounterKind::ALL.iter())
                        .filter(|&&kind| row.counters.get(kind) > L::Count::default());
                    i64::try_from(kinds.count()).unwrap_or(i64::MAX)
                }),
            Quality::CounterKind => {
                i64::try_from(distinct::kinds_of_counters(self.s, slots)).unwrap_or(i64::MAX)
            }
            // Each name of each object, so a Room with both doors unlocked adds two (see CR
            // 709.5) and one with both locked none. A name an effect sets is the only one the
            // object has (see CR 612.8). A face-down permanent has no name (see CR 708.2a).
            Quality::Name => {
                let slots = slots.one_per_stack().sorted(|slot| slot).into_iter();
                let names = slots.map(|slot| self.s.names_of(self.t, slot));
                i64::try_from(vellum_kernel::filter::different_names(names)).unwrap_or(i64::MAX)
            }
        }
    }
}

/// The `stat` an object that has moved last had (see CR 608.2h).
fn known_stat<L: Layout>(stat: Stat, known: &Known<L>) -> i64 {
    match stat {
        // The definition check refuses an amount of base power (`Stat::is_of_a_filter_alone`).
        Stat::Power | Stat::BasePower => known.power.to_i64(),
        Stat::Toughness | Stat::BaseToughness => known.toughness.to_i64(),
        Stat::ManaValue => i64::from(known.mana_value),
        Stat::PowerPlusToughness => (known.power.to_i64()).saturating_add(known.toughness.to_i64()),
        Stat::PowerParity => known.power.to_i64().rem_euclid(2),
    }
}
