//! Changes to the mana a permanent makes when it is tapped for mana ([`ManaChange`]).
//!
//! To tap a permanent for mana is to activate a mana ability of it that has `{T}` in its cost
//! ([CR 106.12](https://yawgatog.com/resources/magic-rules/#R10612)). A triggered ability that
//! triggers on that and could add mana is a triggered mana ability, which resolves immediately
//! without using the stack ([CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b),
//! [CR 605.4a](https://yawgatog.com/resources/magic-rules/#R6054a)).

use crate::effect::Amount;
use crate::filter::Filter;
use crate::mana::{ManaColor, ManaRestriction, ManaSet};

/// A change to the mana produced when a permanent is tapped for mana
/// ([CR 106.12](https://yawgatog.com/resources/magic-rules/#R10612)): either a triggered mana
/// ability that adds additional mana ([`ManaChange::Adds`],
/// [CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b)) or a replacement effect
/// that multiplies the mana produced ([`ManaChange::Multiplies`],
/// [CR 106.12b](https://yawgatog.com/resources/magic-rules/#R10612b)).
#[derive(Clone, Copy, Debug)]
pub enum ManaChange {
    /// "Whenever a player taps [tapped] for mana, that player adds an additional [added]."
    ///
    /// `produced` is the type of mana the tap must have made, as Ultima, Origin of Oblivion's
    /// "Whenever you tap a land for {C}, add an additional {C}" asks ([CR 106.12a]): such an
    /// ability "triggers whenever such a mana ability resolves and produces mana or the
    /// specified type of mana." It triggers once for the tap, however much of that type the tap
    /// made and whatever else it made. The mana it adds is of that same type.
    ///
    /// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
    Adds {
        tapped: Tapped,
        added: Added,
        produced: Option<ManaColor>,
    },
    /// "If you tap [tapped] for mana, it produces [by] times as much of that mana instead."
    /// Replaces the tapped ability's own product; does not multiply mana an [`Adds`](Self::Adds)
    /// change contributes.
    Multiplies { tapped: Filter, by: u8 },
    /// "Whenever [source]'s ability causes you to add one or more mana of the chosen color, add an
    /// additional one mana of that color", as Caged Sun says of a land: the color is the one the
    /// change's source chose as it entered. It triggers once for each resolution of a mana
    /// ability of a permanent the filter accepts, whether or not that ability has {T} in its
    /// cost, and only the source's controller adds mana from it ([CR 106.12a]).
    ///
    /// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
    AddsChosenColor { source: Filter },
    /// "Whenever [tapped] is tapped for mana of the chosen color, its controller adds an additional
    /// one mana of that color", as Gauntlet of Power says of a basic land: the color is the one the
    /// change's source chose as it entered, and the permanent may be any player's, who adds the
    /// mana. It triggers once for each tap that makes some mana of that color ([CR 106.12a]), and
    /// never for a mana ability without {T} in its cost.
    ///
    /// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
    AddsWhenTappedForChosenColor { tapped: Filter },
    /// A matching land tapped for at least `min_amount` mana produces `replacement` instead.
    ReplaceIfAtLeast {
        tapped: Filter,
        min_amount: u8,
        replacement: ManaSet,
    },
    /// "If you tap a matching permanent for mana, it produces one mana of a color of your choice
    /// instead of any other type and amount.", or as much mana as it would, all of the one color
    /// ([`ChosenManaAmount`]). It changes only the taps of the player who controls
    /// the change, who chooses the color for each tap. A tap that would make no mana makes none
    /// ([CR 106.12b]): the effect modifies "the mana production event while such an ability is
    /// resolving and producing mana". Harvest Mage.
    ///
    /// [CR 106.12b]: https://yawgatog.com/resources/magic-rules/#R10612b
    ReplaceWithChosen {
        tapped: Filter,
        amount: ChosenManaAmount,
    },
    /// "If a player taps a matching permanent for mana, it produces colorless mana instead of any
    /// other type.", and "If a land is tapped for mana, it produces {B} instead of any other type."
    /// All the mana of the tap becomes `to`, whoever controls the change. The amount stays as it was,
    /// and so does a restriction on what the mana may be spent on. Mana that a triggered mana ability
    /// adds is not changed. A permanent that several such changes match makes mana of the type that
    /// is applied last, and the player who taps it chooses the order ([CR 616.1]), so they choose one
    /// of the types for all the mana of the tap. Pale Moon, Infernal Darkness, and Naked Singularity,
    /// which has one for each basic land type.
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    ReplaceType { tapped: Filter, to: ManaColor },
    /// "Until end of turn, lands tapped for mana produce mana of the chosen color instead of any
    /// other color.", of the lands of every player. The color is the one that the resolution making
    /// the change chose last, and with none chosen nothing changes. Every colored mana of a
    /// matching tap becomes that color, and colorless mana, which is no color, stays colorless. The
    /// amount stays as it was, and so does a restriction on what the mana may be spent on
    /// ([CR 106.12b]). Only a resolved effect makes this change. Hall of Gemstone.
    ///
    /// [CR 106.12b]: https://yawgatog.com/resources/magic-rules/#R10612b
    ChosenColorInstead { tapped: Filter },
    /// "If target Plains is tapped for mana, it produces colorless mana instead of white mana."
    /// ([CR 106.12b](https://yawgatog.com/resources/magic-rules/#R10612b)): the mana of `color` that a
    /// tap of one of these permanents makes becomes as much colorless mana, whoever controls it, and
    /// mana of other colors stays. Mana that a triggered mana ability adds is not changed. The
    /// permanents are found as the effect begins and are its own from then on, whatever types they
    /// have later ([CR 611.2c](https://yawgatog.com/resources/magic-rules/#R6112c)), and it ends for
    /// one that leaves. Only an [`crate::Effect::ChangeMana`] takes it. Quarum Trench Gnomes.
    ColorlessOf {
        permanents: crate::Objects,
        color: ManaColor,
    },
    /// "Spells and abilities you control that would add colored mana instead add that much [color]
    /// mana." It is of every spell and ability that the player who controls the change controls,
    /// triggered mana abilities and mana abilities without {T} among them, whoever gets the mana, and
    /// not of a permanent that is tapped alone. Each colored mana becomes this color, and colorless
    /// mana, which is no color, stays colorless ([CR 106.1b]). The amount stays as it was, and so does
    /// a restriction on what the mana may be spent on ([CR 106.6]). It changes the color of no
    /// permanent and the type of no land, but what such a land "could produce" is this color
    /// ([CR 106.7]). Only a resolved effect makes this change. False Dawn.
    ///
    /// [CR 106.1b]: https://yawgatog.com/resources/magic-rules/#R1061b
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    ColoredBecomes(ManaColor),
    /// "Whenever [tapped] is tapped for mana, its controller may add an additional [added]. If that
    /// permanent is [the filter of `instead`], its controller may add an additional [the mana of
    /// `instead`] instead. Spend this mana only [spend]." It is a triggered mana ability
    /// ([CR 605.1b]), of any player's permanents, and its mana isn't changed by a replacement of what
    /// the tap produces.
    ///
    /// Nobody is asked. The mana is added, all of it, while the player pays a cost that `spend` lets
    /// it pay, and at any other time it is not added, since it would be of no use and would be lost
    /// as the step ends (see CR 106.4). Snowfall.
    ///
    /// [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
    MayAddRestricted {
        tapped: Filter,
        added: ManaSet,
        instead: Option<(Filter, ManaSet)>,
        spend: &'static ManaRestriction,
    },
}

/// How much mana a [`ManaChange::ReplaceWithChosen`] has a permanent produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChosenManaAmount {
    /// "One mana of a color of your choice instead of any other type and amount."
    One,
    /// "It produces mana of a color of your choice instead of any other type." The amount stays as
    /// it was, and so does a restriction on what the mana may be spent on. All of it is of the one
    /// color. Pulse of Llanowar.
    Same,
}

impl ManaChange {
    /// A [`ManaChange::Adds`] that asks for no particular type of mana from the tap:
    /// "whenever [tapped] is tapped for mana, add [added]"
    /// ([CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a)): such an ability
    /// "triggers whenever such a mana ability resolves and produces mana or the specified
    /// type of mana."
    pub const fn adds(tapped: Tapped, added: Added) -> ManaChange {
        ManaChange::Adds {
            tapped,
            added,
            produced: None,
        }
    }
}

/// Which permanent being tapped for mana triggers a [`ManaChange::Adds`].
#[derive(Clone, Copy, Debug)]
pub enum Tapped {
    /// Any permanent the filter accepts, whoever controls it ("a player taps an Island").
    /// A basic land type in the filter is read through the text changes of the source or the
    /// captured words of the resolving spell.
    A(Filter),
    /// The permanent this Aura is attached to ("enchanted land").
    AttachedTo,
    /// A permanent the filter accepts that the ability's controller taps: "whenever you tap a
    /// creature for mana" (Leyline of Abundance, Badgermole Cub). Whoever controls the
    /// permanent, only its controller tapping it for mana counts, and it is that player who
    /// adds the mana.
    Your(Filter),
    /// A permanent the filter accepts, whoever taps it, where the permanent's own controller adds the
    /// mana: "Whenever a Forest is tapped for mana, its controller adds an additional {G}" (Vernal
    /// Bloom). That is another player than the one who tapped it only where a rule lets them tap
    /// lands they don't control.
    ForItsController(Filter),
}

impl ManaChange {
    /// The filter of the permanents whose mana it changes, if it reads one.
    pub(crate) const fn filter(&self) -> Option<&Filter> {
        match self {
            ManaChange::Adds {
                tapped: Tapped::A(filter) | Tapped::Your(filter) | Tapped::ForItsController(filter),
                ..
            }
            | ManaChange::Multiplies { tapped: filter, .. }
            | ManaChange::ReplaceIfAtLeast { tapped: filter, .. }
            | ManaChange::ReplaceWithChosen { tapped: filter, .. }
            | ManaChange::ReplaceType { tapped: filter, .. }
            | ManaChange::ChosenColorInstead { tapped: filter }
            | ManaChange::MayAddRestricted { tapped: filter, .. }
            | ManaChange::AddsChosenColor { source: filter }
            | ManaChange::AddsWhenTappedForChosenColor { tapped: filter } => Some(filter),
            ManaChange::ColorlessOf { .. }
            | ManaChange::Adds {
                tapped: Tapped::AttachedTo,
                ..
            }
            | ManaChange::ColoredBecomes(_) => None,
        }
    }

    /// Whether the mana it adds goes to the controller of the permanent that was tapped, as "its
    /// controller adds" says, rather than to the player who tapped it. The two differ only where a
    /// rule lets a player tap lands they don't control
    /// ([`Governed::TapOthersLandsForMana`](crate::Governed::TapOthersLandsForMana)).
    pub fn adds_for_its_controller(&self) -> bool {
        match self {
            ManaChange::Adds { tapped, .. } => match tapped {
                Tapped::AttachedTo | Tapped::ForItsController(_) => true,
                // "Whenever a land with the same name as the exiled card is tapped for mana, its
                // controller adds one mana of any type that land produced."
                Tapped::A(filter) => filter.is_named_as_exiled(),
                Tapped::Your(_) => false,
            },
            ManaChange::AddsWhenTappedForChosenColor { .. }
            | ManaChange::MayAddRestricted { .. } => true,
            ManaChange::AddsChosenColor { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ReplaceIfAtLeast { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::ColoredBecomes(_) => false,
        }
    }

    /// The filter of the other permanents that an [`Added::TypeProducedPerNamesake`] counts.
    pub const fn namesakes(&self) -> Option<&'static Filter> {
        match self {
            ManaChange::Adds {
                added: Added::TypeProducedPerNamesake(filter),
                ..
            } => Some(filter),
            ManaChange::Adds { .. }
            | ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ReplaceIfAtLeast { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::ColoredBecomes(_)
            | ManaChange::MayAddRestricted { .. } => None,
        }
    }

    /// The amount that an [`Added::Counted`] reads.
    pub const fn counted(&self) -> Option<&'static Amount> {
        match self {
            ManaChange::Adds {
                added: Added::Counted(_, amount),
                ..
            } => Some(amount),
            ManaChange::Adds { .. }
            | ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ReplaceIfAtLeast { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::ColoredBecomes(_)
            | ManaChange::MayAddRestricted { .. } => None,
        }
    }

    /// Whether an [`Effect::ChangeMana`](crate::Effect::ChangeMana) can make the change: one that
    /// [`adds_what_it_asks`](Self::adds_what_it_asks) and counts nothing, since no permanent is
    /// there to count for ([`Added::Counted`]), and whose mana is not restricted, since the mana
    /// remembers the permanent whose ability added it.
    pub const fn fits_an_effect(&self) -> bool {
        self.adds_what_it_asks()
            && self.counted().is_none()
            && !matches!(self, ManaChange::MayAddRestricted { .. })
    }

    /// What the mana that a [`ManaChange::MayAddRestricted`] adds may be spent on.
    pub const fn spend(&self) -> Option<&'static ManaRestriction> {
        if let ManaChange::MayAddRestricted { spend, .. } = self {
            Some(spend)
        } else {
            None
        }
    }

    /// Whether an addition that asks for a type of mana produced adds mana of that type alone,
    /// the only kind the mana solver reads.
    pub const fn adds_what_it_asks(&self) -> bool {
        match self {
            ManaChange::Adds {
                added,
                produced: Some(color),
                ..
            } => matches!(added, Added::Of(mana) if mana.colors == 1 << color.index()),
            ManaChange::Adds { produced: None, .. }
            | ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ReplaceIfAtLeast { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::ColoredBecomes(_)
            | ManaChange::MayAddRestricted { .. } => true,
        }
    }
}

/// The additional mana a [`ManaChange::Adds`] produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Added {
    /// Fixed mana (High Tide's `{U}`, Wild Growth's `{G}`).
    Of(ManaSet),
    /// One mana of any type that tap produced, chosen by the player when it produced more than
    /// one type (Mana Flare).
    TypeProduced,
    /// "An additional one mana of any type that land produced for each other [filter] with the same
    /// name as it": one mana of any type that tap produced for each permanent but the one tapped
    /// that the filter accepts and that has a name in common with it ([CR 201.2a]), the type
    /// chosen for each when the tap produced more than one. Sasaya's Essence.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    TypeProducedPerNamesake(&'static Filter),
    /// "An additional {G} for each Elf on the battlefield": as much mana of the color as the amount
    /// says, counted as the triggered mana ability resolves and read for the permanent that has the
    /// ability as "this" and its controller as "you", whoever tapped the land. Only a permanent's
    /// ability can add it, not an [`Effect::ChangeMana`](crate::Effect::ChangeMana). Elvish
    /// Guidance.
    Counted(ManaColor, &'static Amount),
    /// One mana of the color chosen for the mana change's source as it entered
    /// (Utopia Sprawl, Shimmerwilds Growth).
    ChosenColor,
    /// `n` mana of any color, or in any combination of colors when `n > 1`
    /// (Fertile Ground, Market Festival).
    AnyColor(u8),
}
