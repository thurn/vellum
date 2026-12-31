//! The qualities a permanent has protection from in its layer results ([`Protections`]).
//!
//! Implements: none. Stores which qualities a permanent has protection from.
//! `vellum_rules`' `replacement::protection` reads it for each part of the ability.

use vellum_card::{
    AbilityIx, CardDef, Colors, Filter, LayerSpec, Modification, Objects, Protection, SparedAuras,
    Types, Words,
};

use crate::chosen::ChosenValue;
use crate::effects::LayerChange;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::{AbilityMask as _, GrantRow, GrantSource};
use crate::reference::Permanent;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The colors and the card types a permanent has protection from, one bit each, as the
/// effects of layer 6 give them and as losing all abilities takes them away. The colors have
/// the bits of [`Colors`], and the nine card types and colorless the bits above them. Any other
/// quality is a row of the table of grants ([`State::protection_rows`]) or is read from the face
/// that prints it ([`is_on_the_face`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Protections(u16);

/// The card types with a bit in [`Protections`], and each one's bit.
const TYPES: [(Types, u16); 9] = [
    (Types::ARTIFACT, 1 << 5),
    (Types::BATTLE, 1 << 6),
    (Types::CREATURE, 1 << 7),
    (Types::ENCHANTMENT, 1 << 8),
    (Types::INSTANT, 1 << 9),
    (Types::KINDRED, 1 << 10),
    (Types::LAND, 1 << 11),
    (Types::PLANESWALKER, 1 << 12),
    (Types::SORCERY, 1 << 13),
];

impl Protections {
    /// Protection from nothing.
    pub const NONE: Protections = Protections(0);

    /// Protection from colorless, as a player chooses it for
    /// [`Protection::ColorlessOrChosenColor`]. It is a bit apart from the five colors, which it
    /// is none of (see CR 105.4).
    pub const COLORLESS: Protections = Protections(1 << 14);

    /// Whether protection from colorless is among them.
    #[inline]
    #[must_use]
    pub const fn from_colorless(self) -> bool {
        self.0 & Protections::COLORLESS.0 != 0
    }

    /// Protection from each of `colors`.
    #[inline]
    #[must_use]
    pub const fn from_colors(colors: Colors) -> Protections {
        Protections((colors.0 & Colors::ALL.0) as u16)
    }

    /// These without protection from `colors`.
    #[inline]
    #[must_use]
    pub const fn without_colors(self, colors: Colors) -> Protections {
        Protections(self.0 & !Protections::from_colors(colors).0)
    }

    /// Protection from each card type in `types`.
    #[must_use]
    pub fn from_types(types: Types) -> Protections {
        TYPES.iter().fold(Protections::NONE, |acc, &(one, bit)| {
            if types.contains(one) {
                Protections(acc.0 | bit)
            } else {
                acc
            }
        })
    }

    /// Protection from each source that `filter` accepts, or `None` where the bits can't say it.
    #[must_use]
    pub fn from_filter(filter: &Filter) -> Option<Protections> {
        let Filter::Types(types) = filter else {
            return None;
        };
        TYPES
            .iter()
            .find_map(|&(one, bit)| (one == *types).then_some(Protections(bit)))
    }

    /// Protection from everything in either.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Protections) -> Protections {
        Protections(self.0 | other.0)
    }

    /// The colors among them.
    #[inline]
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the mask keeps the five lowest bits"
    )]
    pub const fn colors(self) -> Colors {
        Colors((self.0 & Colors::ALL.0 as u16) as u8)
    }

    /// The card types among them.
    #[inline]
    #[must_use]
    pub fn types(self) -> Types {
        const TYPE_BITS: u16 = 0b0011_1111_1110_0000;
        if self.0 & TYPE_BITS == 0 {
            return Types::NONE;
        }
        (TYPES.iter())
            .filter(|(_, bit)| self.0 & bit != 0)
            .fold(Types::NONE, |types, &(one, _)| types.union(one))
    }
}

/// Whether the rules read the protection that a static ability of a face gives by `spec` from
/// that face, for as long as the permanent has the ability: always, and to the permanent itself.
/// Any other protection the bits of [`Protections`] can't say has a row of the table of grants.
#[must_use]
pub fn is_on_the_face(spec: &LayerSpec) -> bool {
    matches!(spec.affected, Objects::This) && spec.condition.is_none()
}

/// One protection a permanent has from an effect, by a row of the table of grants.
#[derive(Clone, Copy, Debug)]
pub struct GivenProtection<L: Layout> {
    /// What it is from, with no [`Protection::Sparing`].
    pub from: Protection,
    /// The Auras that the effect doesn't remove.
    pub spared: Option<SparedAuras>,
    /// The permanent whose static ability gives it, if one does.
    pub giver: Option<L::Slot>,
    /// Who "your" names: the controller of that permanent, or of the resolved effect.
    pub you: Seat,
    /// The text changes its words are read with.
    pub words: Words,
    /// What the permanent that first had it had chosen, which a resolved effect that lent it keeps
    /// ([`LayerChange::ProtectChosen`]). Any other reads what its `giver` chose.
    pub chosen: Option<ChosenValue<L>>,
    /// The colors that the permanent lost protection from after this gave it some, which it gives
    /// none from ([`LayerChange::LoseProtectionFrom`]).
    pub except: Colors,
}

impl<L: Layout> State<L> {
    /// Whether an effect that gives protection applied in the last run of the layers
    /// ([`crate::event::Replaces::PROTECTION`]), so that a permanent may have protection: the
    /// gate of every test of protection. One AND, with no test of whether the layer results
    /// are current, since protection is read from those results.
    #[inline]
    pub fn may_protect(&self) -> bool {
        self.replacing.protects()
    }

    /// The colors and card types this permanent has protection from (see [CR 702.16a]).
    /// While no effect gives protection, this reads only [`crate::event::Replaces::PROTECTION`].
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    #[inline]
    pub fn protection(&self, permanent: Permanent<L>) -> Protections {
        if !self.may_protect() {
            return Protections::NONE;
        }
        self.derived(permanent.slot()).protection
    }

    /// Whether the permanent in `slot` has protection from anything (see [CR 702.16a]):
    /// from colors or card types in its layer results, from a row of the table of grants, or
    /// from a quality that a static ability of its own face always gives it.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    #[cold]
    #[allow(
        clippy::disallowed_methods,
        reason = "a protection the results have no bit for is read from the face that says it"
    )]
    pub fn has_any_protection(&self, t: &GameTable, slot: L::Slot) -> bool {
        let Some(permanent) = self.permanent_at(slot).filter(|_| self.may_protect()) else {
            return false;
        };
        let printed = (self.copiable(slot).face(t).abilities.iter().enumerate()).any(|(i, a)| {
            a.layer().is_some_and(|spec| {
                is_on_the_face(spec)
                    && u8::try_from(i).is_ok_and(|i| self.has_ability(slot, AbilityIx::new(i)))
                    && spec.modifications.iter().any(|m| {
                        // Colors are in the bits.
                        matches!(m, Modification::AddProtection(from)
                            if !matches!(from, Protection::ColorWords(_) | Protection::ChosenColor))
                    })
            })
        });
        self.protection(permanent) != Protections::NONE
            || printed
            || self.protection_rows(t, slot).next().is_some()
    }

    /// The protection the permanent in `slot` has from the rows of the table of grants that give
    /// one ([`LayerChange::Protect`]), which the bits of [`State::protection`] can't say.
    pub fn protection_rows<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = GivenProtection<L>> + 's {
        let granted = self.granted_to(slot);
        (self.grant_rows().iter().enumerate())
            .filter(move |&(k, _)| granted.has_row(k))
            .filter_map(move |(k, &row)| {
                let given = self.given_protection(t, row)?;
                Some(GivenProtection {
                    except: self.lost_protection(t, slot, Some(k)),
                    ..given
                })
            })
    }

    /// The colors that effects took the protection of the permanent in `slot` from
    /// ([`LayerChange::LoseProtectionFrom`]), where the bits of [`State::protection`] can't say what
    /// is left: those of the rows of the table of grants past the one at `after`, or of all of them.
    /// The rows are in the order the changes applied (see [CR 613.7]), so a protection keeps every
    /// color that was lost before it was given.
    ///
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    ///
    /// One test in a game with no card that takes such protection.
    #[inline]
    pub fn lost_protection(&self, t: &GameTable, slot: L::Slot, after: Option<usize>) -> Colors {
        if t.can(Capability::LosesProtectionFromColors) {
            self.lost_by_row(slot, after)
        } else {
            Colors::NONE
        }
    }

    #[cold]
    #[inline(never)]
    fn lost_by_row(&self, slot: L::Slot, after: Option<usize>) -> Colors {
        let granted = self.granted_to(slot);
        (self.grant_rows().iter().enumerate())
            .filter(|&(k, _)| after.is_none_or(|after| k > after) && granted.has_row(k))
            .filter_map(|(_, &row)| self.protection_loss(row))
            .fold(Colors::NONE, Colors::union)
    }

    /// The colors that `row` takes protection from, if it is one of [`loss_row`]'s.
    fn protection_loss(&self, row: GrantRow<L>) -> Option<Colors> {
        row.protection()?;
        let GrantSource::Effect(index) = row.source else {
            return None;
        };
        if let LayerChange::LoseProtectionFrom(colors) = self.layer_effects().nth(index.into())?.2 {
            Some(colors)
        } else {
            None
        }
    }

    /// Whether `row` names a protection that its source gives or takes, for the invariants.
    pub(crate) fn gives_protection(&self, t: &GameTable, row: GrantRow<L>) -> bool {
        self.given_protection(t, row).is_some() || self.protection_loss(row).is_some()
    }

    fn given_protection(&self, t: &GameTable, row: GrantRow<L>) -> Option<GivenProtection<L>> {
        let place = row.protection()?;
        let (from, giver, you, words, chosen) = match row.source {
            GrantSource::Permanent(giver) => (
                static_protections(t.def(row.card)).nth(usize::from(place))?,
                Some(giver),
                self.controller(giver),
                self.words_of(giver),
                None,
            ),
            GrantSource::Effect(index) => {
                let (_, _, change) = self.layer_effects().nth(index.into())?;
                if let LayerChange::Protect { number, you, words } = change {
                    (t.protection(number), None, you, words, None)
                } else if let LayerChange::ProtectChosen {
                    number,
                    you,
                    chosen,
                } = change
                {
                    (t.protection(number), None, you, Words::NONE, Some(chosen))
                } else {
                    return None;
                }
            }
            GrantSource::Counter | GrantSource::Sticker(_) => return None,
        };
        let (from, spared) = from.sparing();
        Some(GivenProtection {
            from,
            spared,
            giver,
            you,
            words,
            chosen,
            except: Colors::NONE,
        })
    }

    /// Whether the permanent in `slot`, which has the rows in `granted` as the layers have applied so
    /// far, has protection from colors that the bits of [`Protections`] can't say, by a row or by its
    /// face: from the colors of objects, or from colors by an ability that spares some Auras.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "the protection a face prints is read from the face"
    )]
    pub fn protects_from_colors_by_row(
        &self,
        t: &GameTable,
        slot: L::Slot,
        granted: L::AbilityMask,
    ) -> bool {
        let of_row = |row: &GrantRow<L>| {
            let place = usize::from(row.protection()?);
            match row.source {
                GrantSource::Permanent(_) => static_protections(t.def(row.card)).nth(place),
                GrantSource::Effect(index) => {
                    let change = self.layer_effects().nth(index.into())?.2;
                    if let LayerChange::Protect { number, .. }
                    | LayerChange::ProtectChosen { number, .. } = change
                    {
                        Some(t.protection(number))
                    } else {
                        None
                    }
                }
                GrantSource::Counter | GrantSource::Sticker(_) => None,
            }
        };
        let by_row = (self.grant_rows().iter().enumerate())
            .any(|(k, row)| granted.has_row(k) && of_row(row).is_some_and(is_from_colors));
        by_row
            || (self.definition(slot).face(t).abilities.iter())
                .filter_map(vellum_card::Ability::layer)
                .filter(|spec| is_on_the_face(spec))
                .flat_map(|spec| spec.modifications)
                .any(|m| {
                    matches!(*m, Modification::AddProtection(from)
                        if needs_a_row(from) && is_from_colors(from))
                })
    }
}

/// Whether `from` is protection from colors one by one, some of which a permanent may lose
/// (see [CR 702.16i]): "“Protection from each [set of characteristics, qualities, or players]” is
/// shorthand for “protection from [A],” “protection from [B],” and so on for each characteristic,
/// quality, or player in the set."
///
/// [CR 702.16i]: https://yawgatog.com/resources/magic-rules/#R70216i
fn is_from_colors(from: Protection) -> bool {
    matches!(
        from.sparing().0,
        Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ColorsOf(_)
            | Protection::OutsideCommanderIdentity
    )
}

/// The row of the table of grants by which a permanent lost protection from colors to the effect
/// `source` of `card` ([`LayerChange::LoseProtectionFrom`], [`State::lost_protection`]). It gives
/// nothing.
#[cold]
pub fn loss_row<L: Layout>(card: L::Card, source: GrantSource<L>) -> GrantRow<L> {
    GrantRow::protecting(card, 0, source)
}

/// The protections that effects of the game's cards give and [`Protections`] can't say, each
/// once, in the order of the cards: a stored effect names one by its number
/// ([`GameTable::protection`]).
///
/// # Panics
///
/// For a game with more than 256 of them.
pub(crate) fn of(defs: &[&CardDef]) -> Vec<Protection> {
    let found = std::cell::RefCell::new(Vec::new());
    let note = |modifications: &[Modification]| {
        for m in modifications {
            if let Modification::AddProtection(from) = *m
                && needs_a_row(from)
                && !found.borrow().contains(&from)
            {
                found.borrow_mut().push(from);
            }
        }
    };
    for face in defs.iter().flat_map(|def| def.faces) {
        for ability in face.abilities.iter().chain(face.grants) {
            if let Some(spec) = ability.layer() {
                note(spec.modifications);
            }
            for effect in ability.data_effects() {
                effect.any(&|instruction| {
                    note(instruction.modifications());
                    false
                });
            }
        }
    }
    let mut found = found.into_inner();
    // What a resolved effect lends of a protection that spares some Auras spares none
    // ([`LayerChange::protect`]). Last, so that the others keep their numbers.
    for at in 0..found.len() {
        let from = found[at].sparing().0;
        if needs_a_row(from) && !found.contains(&from) {
            found.push(from);
        }
    }
    assert!(
        found.len() <= 256,
        "a stored effect numbers a protection in a byte"
    );
    found
}

/// The protections that static abilities of `def` give and [`Protections`] can't say, in the
/// order its faces print them: a row of the table of grants names one by its place.
fn static_protections(def: &CardDef) -> impl Iterator<Item = Protection> {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(vellum_card::Ability::layer)
        .flat_map(|spec| spec.modifications)
        .filter_map(|m| {
            if let Modification::AddProtection(from) = *m
                && needs_a_row(from)
            {
                Some(from)
            } else {
                None
            }
        })
}

/// The row of the table of grants for the protection with `number` among the game's, which an
/// effect of `source` gives and `card` prints.
#[cold]
pub fn row<L: Layout>(
    t: &GameTable,
    card: L::Card,
    number: u8,
    source: GrantSource<L>,
) -> GrantRow<L> {
    let place = match source {
        GrantSource::Permanent(_) => static_protections(t.def(card))
            .position(|from| from == t.protection(number))
            .and_then(|place| u8::try_from(place).ok())
            .expect("a static ability of the card gives the protection"),
        // The effect itself holds the number.
        GrantSource::Effect(_) | GrantSource::Counter | GrantSource::Sticker(_) => 0,
    };
    GrantRow::protecting(card, place, source)
}

/// What the card `card` has protection from on its front face, for the permanent in `to` that
/// borrows it ([`Modification::BorrowProtection`]): those the bits can say are returned, and
/// `add_row` is given a row of the table of grants for each other. The permanent has the ability as
/// its own, so its row names the permanent itself and "your" is its controller. A protection from
/// something the card would have chosen on the battlefield is from nothing.
#[cold]
pub fn borrowed<L: Layout>(
    t: &GameTable,
    card: L::Card,
    to: L::Slot,
    add_row: &mut dyn FnMut(GrantRow<L>) -> Result<(), Full>,
) -> Result<Protections, Full> {
    let mut bits = Protections::NONE;
    // The front face's come first among the protections a row counts ([`static_protections`]).
    let mut place = 0;
    let front = t.def(card).faces.first();
    let specs = (front.into_iter()).flat_map(|face| {
        face.abilities
            .iter()
            .filter_map(vellum_card::Ability::layer)
    });
    for spec in specs {
        for m in spec.modifications {
            let Modification::AddProtection(from) = *m else {
                continue;
            };
            let has = is_on_the_face(spec);
            match from {
                Protection::ColorWords(colors) if has => {
                    bits = bits.union(Protections::from_colors(colors.read(&Words::NONE)));
                }
                Protection::From(filter)
                    if let Some(types) = Protections::from_filter(filter)
                        && has =>
                {
                    bits = bits.union(types);
                }
                _ if needs_a_row(from) => {
                    if has
                        && !matches!(from, Protection::ChosenName)
                        && !matches!(from, Protection::From(filter) if filter.reads_chosen())
                    {
                        add_row(GrantRow::protecting(
                            card,
                            place,
                            GrantSource::Permanent(to),
                        ))?;
                    }
                    place += 1;
                }
                Protection::ColorWords(_)
                | Protection::ChosenColor
                | Protection::ChosenName
                | Protection::ColorlessOrChosenColor
                | Protection::ArtifactOrChosenColor
                | Protection::SourceChosenColor
                | Protection::OutsideCommanderIdentity
                | Protection::From(_)
                | Protection::PermanentsCastThisTurn
                | Protection::ColorsOf(_)
                | Protection::CardTypesOf(_)
                | Protection::ManaValuesOf(_)
                | Protection::Sparing(..) => {}
            }
        }
    }
    Ok(bits)
}

/// Whether [`Protections`] can't say `from` when it is on another permanent than the one that
/// prints it: neither colors that are settled as the effect applies nor a card type with a bit.
pub(crate) fn needs_a_row(from: Protection) -> bool {
    match from {
        Protection::ColorWords(_)
        | Protection::ChosenColor
        | Protection::ColorlessOrChosenColor
        | Protection::ArtifactOrChosenColor
        | Protection::SourceChosenColor => false,
        Protection::From(filter) => Protections::from_filter(filter).is_none(),
        Protection::ChosenName
        | Protection::PermanentsCastThisTurn
        | Protection::ColorsOf(_)
        | Protection::CardTypesOf(_)
        | Protection::ManaValuesOf(_)
        | Protection::OutsideCommanderIdentity
        | Protection::Sparing(..) => true,
    }
}

impl<L: Layout> LayerChange<L> {
    /// The change by which a resolved effect gives protection from `from`, a quality with no bit in
    /// [`Protections`] that a card of the game names, read for `you` through `words`, or with what
    /// `chosen` says where it names a choice. `None` where nothing was chosen, which is protection
    /// from nothing.
    pub fn protect(
        t: &GameTable,
        from: Protection,
        you: Seat,
        words: Words,
        chosen: Option<ChosenValue<L>>,
    ) -> Option<LayerChange<L>> {
        let number = t.number_of_protection(from)?;
        let reads_chosen = match from {
            Protection::ChosenName => true,
            Protection::From(filter) => filter.reads_chosen() || from.targeted_player().is_some(),
            Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity
            | Protection::PermanentsCastThisTurn
            | Protection::ColorsOf(_)
            | Protection::CardTypesOf(_)
            | Protection::ManaValuesOf(_)
            | Protection::Sparing(..) => false,
        };
        if reads_chosen {
            return Some(LayerChange::ProtectChosen {
                number,
                you,
                chosen: chosen?,
            });
        }
        Some(LayerChange::Protect { number, you, words })
    }
}

impl GameTable {
    /// The number of `from` among the protections that need a row ([`LayerChange::Protect`]).
    pub(crate) fn number_of_protection(&self, from: Protection) -> Option<u8> {
        let at = self.protections().iter().position(|&had| had == from)?;
        u8::try_from(at).ok()
    }

    /// The protection with this number.
    pub fn protection(&self, number: u8) -> Protection {
        self.protections()[usize::from(number)]
    }
}
