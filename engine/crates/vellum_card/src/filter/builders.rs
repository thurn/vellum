//! Filters a card file writes as a function or a constant.

use super::{Filter, Stat};
use crate::characteristics::{Colors, Subtype, Supertypes, Types};
use crate::counter::CounterKind;
use crate::ids::Zone;
use crate::words::{ColorWords, SubtypeWord};
use crate::{CastNumber, Players};

impl Filter {
    /// "Another": everything but the object the text is on.
    pub const ANOTHER: Filter = Filter::Not(&Filter::OneOf(&crate::Objects::This));

    /// Whether this is "another [permanent]": [`Filter::ANOTHER`], alone or as one part of
    /// [`Filter::All`].
    pub fn is_another(&self) -> bool {
        *self == Filter::ANOTHER
            || matches!(self, Filter::All(parts) if parts.contains(&Filter::ANOTHER))
    }

    /// "Your commander" designates a card you own, regardless of its zone or controller.
    pub const YOUR_COMMANDER_CARD: Self = Self::All(&[Self::Commander, Self::Owned(&Players::You)]);

    /// "Target opponent whose turn it is", for a player target. The condition is read
    /// from the perspective of each candidate opponent. Among the filters of a permanent target,
    /// it is "target creature that player controls" (Delirium): only what that opponent controls.
    pub const ACTIVE_OPPONENT: Self = Self::Whose(&Players::Who(
        &Players::EachOpponent,
        &crate::Condition::TurnOf(Players::You),
    ));
}

/// [`Filter::WithCounter`] of one kind: "creatures you control with +1/+1 counters on them", Dauthi
/// Voidwalker's "card with a void counter on it" and Aquastrand Spider's "creature with a +1/+1
/// counter on it".
pub const fn with_counter(kind: CounterKind) -> Filter {
    Filter::WithCounter(Some(kind))
}

/// [`Filter::WithCounter`] of any kind: Flitterwing Nuisance's and Leatherhead's "with a counter on
/// it", and under [`Filter::Not`], Heartless Act's "creature with no counters on it". Counters of
/// the same name are interchangeable (see CR 122.1), so any one counter of any kind satisfies it.
pub const fn with_any_counter() -> Filter {
    Filter::WithCounter(None)
}

/// [`Filter::CountersAtLeast`]: "a creature with three or more level counters on it", as Champion's
/// Drake says. The counters are those on the object now, whatever put them there (see CR 122.1).
pub const fn with_counters_at_least(kind: CounterKind, count: u8) -> Filter {
    Filter::CountersAtLeast(kind, count)
}

/// [`Filter::HasLevelUp`]: "each creature you control with level up", as Venerated Teacher says. It
/// is read of the abilities the object has now: a creature that has lost its abilities has none, a
/// copy of a leveler has it, and an ability that an effect gives counts. A Class has none
/// ([CR 702.87c]): "Some enchantments have the subtype Class and associated abilities that give them
/// a class level. These are not the same as level up abilities".
///
/// [CR 702.87c]: https://yawgatog.com/resources/magic-rules/#R70287c
pub const fn with_level_up() -> Filter {
    Filter::HasLevelUp
}

/// [`Filter::HasModular`]: "each creature you control with modular", as Arcbound Overseer says. An
/// object has modular while it has either of the two abilities the keyword stands for
/// ([CR 702.43a]): "“Modular N” means “This permanent enters with N +1/+1 counters on it” and
/// “When this permanent is put into a graveyard from the battlefield, you may put a +1/+1 counter
/// on target artifact creature for each +1/+1 counter on this permanent.”" It is read of the
/// abilities the object has now, as [`with_level_up`] is.
///
/// [CR 702.43a]: https://yawgatog.com/resources/magic-rules/#R70243a
pub const fn with_modular() -> Filter {
    Filter::HasModular
}

/// [`Filter::HasFading`]: "each permanent with fading you control", as Parallax Inhibitor says. An
/// object has fading while it has the first of the two abilities the keyword stands for
/// ([CR 702.32a]): "“Fading N” means “This permanent enters with N fade counters on it” and “At the
/// beginning of your upkeep, remove a fade counter from this permanent. If you can’t, sacrifice the
/// permanent.”" It is read of the abilities the object has now, as [`with_level_up`] is, and not of
/// its counters: a permanent whose last fade counter is gone still has fading, and one that has lost
/// its abilities has none.
///
/// [CR 702.32a]: https://yawgatog.com/resources/magic-rules/#R70232a
pub const fn with_fading() -> Filter {
    Filter::HasFading
}

/// [`Filter::HasCumulativeUpkeep`]: "white enchantment you control that doesn't have cumulative
/// upkeep", as Balduvian Shaman says in [`Filter::Not`]. An object has it while it has the one ability
/// the keyword stands for, whatever its cost ([CR 702.24a]): "Cumulative upkeep is a triggered ability
/// that imposes an increasing cost on a permanent." It is read of the abilities the object has now, as
/// [`with_level_up`] is: one that an effect gave counts, and a permanent that has lost its abilities
/// has none, whatever age counters are on it.
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
pub const fn with_cumulative_upkeep() -> Filter {
    Filter::HasCumulativeUpkeep
}

/// [`Filter::CommanderKeyword`]: "a card with doctor's companion", as An Unearthly Child says. It
/// takes an object with exactly this ability ([CR 702.124n]): "If an effect refers to a partner
/// ability by name, it means only that partner ability and not any others." It is read of the
/// abilities the object has now, in any zone, as [`with_level_up`] is.
///
/// [CR 702.124n]: https://yawgatog.com/resources/magic-rules/#R702124n
pub const fn with_commander_keyword(keyword: &'static crate::CommanderKeyword) -> Filter {
    Filter::CommanderKeyword(keyword)
}

/// [`Filter::Least`]: a permanent with one of the types `among` and none of the types `except`
/// whose `stat` is the least of all such permanents, whoever controls them. "Nonland permanent
/// with the lowest mana value" (Culling Scales) is of [`Types::PERMANENT`] except
/// [`Types::LAND`], so an artifact that is also a land is not compared. Every permanent tied for
/// the least passes. A token that copies nothing has mana value 0 (see CR 202.3).
pub const fn with_least(stat: Stat, among: Types, except: Types) -> Filter {
    Filter::Least(stat, among, except)
}

/// [`Filter::SpellCastOrdinalThisTurn`]: "that's the second spell cast this turn", of 2, as Second
/// Guess says. The spells of every player count, from 1, each as it becomes cast ([CR 601.2i]), so
/// one that has been countered since counts still. A copy of a spell was not cast
/// ([CR 707.10]: "a copy of a spell isn't cast"), so it is none of them and never passes. Nothing
/// off the stack passes.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub const fn nth_cast_this_turn(n: u8) -> Filter {
    Filter::SpellCastOrdinalThisTurn(CastNumber::InTurn(n))
}

/// [`Filter::SpellCastOrdinalThisTurn`] among the spells that the same player cast: with
/// "you control" and the stack, "the first spell you cast each turn", of 1, as Maelstrom Nexus says.
/// Every spell that player cast this turn counts, one cast before the permanent that asks was on
/// the battlefield too. A copy of a spell is none of them, as for [`nth_cast_this_turn`].
pub const fn nth_cast_by_its_caster(n: u8) -> Filter {
    Filter::SpellCastOrdinalThisTurn(CastNumber::ByCaster(n))
}

/// [`Filter::CouldEnchant`]: "that could enchant it", as Bruna, Light of Alabaster says of Aura
/// cards in a graveyard and a hand. It is an Aura whose enchant abilities allow one of `hosts`
/// ([CR 702.5a]): "The enchant ability restricts what an Aura spell can target and what an Aura
/// can enchant." Protection from the Aura forbids it, and hexproof and shroud do not, as the host
/// is no target. A card off the battlefield is asked as it would exist there under your control.
/// Only the instructions of a resolving spell or ability read it.
///
/// [CR 702.5a]: https://yawgatog.com/resources/magic-rules/#R7025a
pub const fn could_enchant(hosts: &'static crate::Objects) -> Filter {
    Filter::CouldEnchant(hosts)
}

/// [`Filter::EnchantableByAll`]: a permanent that each of `auras` could enchant, as an effect that
/// moves several Auras together asks of the one permanent they go to. Glamer Spinners' ruling: "it
/// must be able to be enchanted by all the Auras attached to the targeted permanent." Each Aura is
/// asked as [`could_enchant`] asks it. If there are no such Auras, every permanent passes. Only the
/// instructions of a resolving spell or ability read it.
pub const fn enchantable_by_all(auras: &'static crate::Objects) -> Filter {
    Filter::EnchantableByAll(auras)
}

/// [`Filter::HasTapAbility`]: "that has an activated ability with {T} in its cost" ([CR 107.5]):
/// "The tap symbol is {T}." Mana abilities count, and so do that of a basic land type and an
/// ability that an effect gave. An ability whose cost has {Q}, or taps some other permanent, is
/// none. The layers don't read it, so a static ability can't have it. Magewright's Stone.
///
/// [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
pub const fn has_tap_ability() -> Filter {
    Filter::HasTapAbility
}

/// [`Filter::HasRampage`]: "if it doesn't have rampage" asks for its opposite. Any ability the
/// object has now counts, printed or given by an effect, whose [`crate::Ability::rampage_n`] is
/// some number ([CR 702.23a]): "“Rampage N” means “Whenever this creature becomes blocked, it gets
/// +N/+N until end of turn for each creature blocking it beyond the first.”" Rapid Fire.
///
/// [CR 702.23a]: https://yawgatog.com/resources/magic-rules/#R70223a
pub const fn has_rampage() -> Filter {
    Filter::HasRampage
}

/// [`Filter::SharesColorWithLibraryTop`]: "creatures you control that share a color with that
/// card", beside an "as long as" that names the top card of your library. No player need know the
/// card. A colorless object or card shares a color with nothing (see CR 105.2c), and an empty
/// library has no top card. A static ability may ask it only of the permanents it affects, which
/// the layers find again when the top card changes. Crown of Convergence.
pub const fn shares_color_with_library_top() -> Filter {
    Filter::SharesColorWithLibraryTop
}

/// [`Filter::RepresentedByCard`]: "an instant or sorcery card", of what a player casts. A copy of a
/// card that an effect says to cast was cast ([CR 707.12]): "the copy is created in the same zone
/// the object is in and then cast while another spell or ability is resolving." It is a spell
/// still, and no card. Nothing off the stack passes. Eye of the Storm.
///
/// [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
pub const fn represented_by_card() -> Filter {
    Filter::RepresentedByCard
}

/// [`Filter::HasDealtCombatDamage`]: under [`Filter::Not`], "as long as they haven't dealt combat
/// damage yet". Only the damage of the combat damage step is combat damage ([CR 120.2a]): "Each
/// attacking and blocking creature deals combat damage equal to its power during the combat damage
/// step." Damage to a player and to a permanent both count, and damage that was prevented was not
/// dealt (see CR 615.6). A permanent that left and returned is a new object that has dealt none
/// (see CR 400.7). Ruric Thar, Magecrusher.
///
/// [CR 120.2a]: https://yawgatog.com/resources/magic-rules/#R1202a
pub const fn has_dealt_combat_damage() -> Filter {
    Filter::HasDealtCombatDamage
}

/// [`Filter::Prepared`]. Of a permanent, whether it has the designation ([CR 723.3a]): "Prepared is
/// a designation that acts as a marker which rules and effects can identify." Under
/// [`Filter::Not`] it is Woodwork Prodigy's "if this creature isn't prepared". Of a spell, whether
/// it is a prepare spell, as Codie, Ravenous Codex's "whenever you cast a prepared spell" asks. A
/// copy of one is one too ([CR 723.3d]): "If a prepare spell is copied, the copy is also a prepare
/// spell." A creature spell cast from the same card is not one, and neither is an object in any
/// other zone. The layers don't read it, so a static ability can't have it.
///
/// [CR 723.3a]: https://yawgatog.com/resources/magic-rules/#R7233a
/// [CR 723.3d]: https://yawgatog.com/resources/magic-rules/#R7233d
pub const fn prepared() -> Filter {
    Filter::Prepared
}

/// [`Filter::ColorCount`] of 2: "that's exactly two colors", as Niv-Mizzet, Supreme says.
pub const fn two_colors() -> Filter {
    Filter::ColorCount(2)
}

// A `Filter` is held by value in slices of every card's targets and effects, so a variant that
// grows it grows them all.
const _: () = assert!(size_of::<Filter>() == 24);

impl Filter {
    /// "A permanent or suspended card", as Shivan Sand-Mage says, for something that looks on the
    /// battlefield and in exile ([`crate::TargetKind::PermanentOrExiledCard`],
    /// [`crate::CostPart::remove_counter_from_permanent_or_suspended`]).
    pub const PERMANENT_OR_SUSPENDED: Filter =
        Filter::AnyOf(&[Filter::InZone(Zone::Battlefield), Filter::Suspended]);

    /// "Outlaw" ([CR 700.12]): "The term outlaw refers to an object that has the Assassin,
    /// Mercenary, Pirate, Rogue, and/or Warlock creature types." On the battlefield it takes
    /// permanents, creature or not ([CR 700.12a]): "Only outlaw permanents are considered for
    /// these effects unless otherwise specified."
    ///
    /// [CR 700.12]: https://yawgatog.com/resources/magic-rules/#R70012
    /// [CR 700.12a]: https://yawgatog.com/resources/magic-rules/#R70012a
    pub const OUTLAW: Filter = Filter::AnyOf(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Subtype(Subtype::Mercenary),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Rogue),
        Filter::Subtype(Subtype::Warlock),
    ]);

    /// The ten color pairs, each as "a card that's exactly those colors"
    /// ([`crate::Taken::OneOfEachColorPair`]).
    pub const COLOR_PAIRS: Filter = Filter::AnyOf(&[
        Filter::All(&[
            Filter::Colors(Colors::WHITE),
            Filter::Colors(Colors::BLUE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::WHITE),
            Filter::Colors(Colors::BLACK),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLUE),
            Filter::Colors(Colors::BLACK),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLUE),
            Filter::Colors(Colors::RED),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::RED),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::GREEN),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::RED),
            Filter::Colors(Colors::GREEN),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::RED),
            Filter::Colors(Colors::WHITE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::GREEN),
            Filter::Colors(Colors::WHITE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::GREEN),
            Filter::Colors(Colors::BLUE),
            Filter::ColorCount(2),
        ]),
    ]);

    /// The three qualities that each make an object historic ([`Filter::Historic`]).
    pub const HISTORIC_PARTS: [Filter; 3] = [
        Filter::Types(Types::ARTIFACT),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Subtype(Subtype::Saga),
    ];

    /// Whether an object with these card types and supertypes is historic
    /// ([`Filter::Historic`]). `saga` says whether it has the Saga subtype, and is asked only of
    /// an object that is neither an artifact nor legendary.
    #[inline]
    pub fn is_historic(types: Types, supertypes: Supertypes, saga: impl FnOnce() -> bool) -> bool {
        types.intersects(Types::ARTIFACT) || supertypes.intersects(Supertypes::LEGENDARY) || saga()
    }

    /// Has `subtype`, as the card's text prints it.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Subtype(subtype: Subtype) -> Filter {
        Filter::SubtypeWord(SubtypeWord::new(subtype))
    }

    /// Is at least one of `colors`, as the card's text prints them.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Colors(colors: Colors) -> Filter {
        Filter::ColorWords(ColorWords::new(colors))
    }

    /// Is at least one of `colors`, where the card prints no word for them
    /// ([`ColorWords::unprinted`]).
    pub const fn colors_unprinted(colors: Colors) -> Filter {
        Filter::ColorWords(ColorWords::unprinted(colors))
    }

    /// Has "one or more [color] mana symbols in its mana cost" ([`Filter::ManaCostHasColor`]), the
    /// colors being those the card's text prints. A hybrid symbol is each of its colors (see
    /// CR 107.4e) and a Phyrexian symbol is its color (see CR 107.4f). A color indicator is no
    /// symbol. [`crate::Amount::ManaSymbols`] counts the symbols. Namor the Sub-Mariner.
    pub const fn with_mana_symbol(colors: Colors) -> Filter {
        Filter::ManaCostHasColor(ColorWords::new(colors))
    }
}
