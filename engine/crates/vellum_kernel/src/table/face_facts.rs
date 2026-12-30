//! Facts about a face that are reused in per-permanent scans.
//!
//! Implements: none. Indexes facts from the card vocabulary.

use vellum_card::{
    Ability, AbilityIx, AbilityKind, Amount, CardDef, Condition, Designation, Face, FaceIx,
    Keywords, Node, Objects, PaidAmount, Players, Rewrite, Types, Words, Zone, ZoneSet,
};

use crate::ids::CardId;
use crate::query::DefinitionKey;
use crate::static_ability::Inputs;

use super::{Capabilities, Capability, GameTable, ManaFace, is_costly, is_tap_for_mana, land_mana};

const MANA_CHANGE: u8 = 1;
const OFF_BATTLEFIELD_STATIC: u8 = 2;
const TAPS_FOR_MULTIPLE: u8 = 4;
const LAYER_EFFECT: u8 = 8;
const UNCONDITIONAL_RULES_FOR_ALL: u8 = 16;
const RECONFIGURES: u8 = 32;
const DAYBOUND: u8 = 64;
const NIGHTBOUND: u8 = 128;

/// The bits of `FaceFacts::mana_flags`.
const COSTLY_MANA: u8 = 1;
const MANA_BEYOND_TAP: u8 = 2;
/// A face flag kept in `FaceFacts::mana_flags`, whose byte has room that `flags` lacks.
const STARTS_ENGINES: u8 = 4;
const UNTAP_MANA: u8 = 8;
const RESTRICTED_MANA: u8 = 16;
/// What the face reads of the mana spent to cast it, which every payment for a spell asks.
const READS_COLORS_SPENT: u8 = 32;
const READS_MANA_SPENT: u8 = 64;
const READS_COLOR_SPENT: u8 = 128;

/// What the engine's scans over every permanent read of a face, found once per game rather
/// than from its abilities each time.
#[derive(Clone, Copy, Debug)]
pub struct FaceFacts {
    /// What it makes as a mana source.
    pub mana: ManaFace,
    /// The kinds of mana the intrinsic abilities of its basic land types make that its
    /// abilities do not write out, a bit per [`vellum_card::ManaColor`] ([`land_mana`]).
    pub land_mana: u8,
    /// The face flags share a byte to keep each face's facts in 16 bytes.
    flags: u8,
    /// The face's mana flags, sharing a byte for the same reason: whether it has a mana ability
    /// that does more than add its mana ([`FaceFacts::has_costly_mana`]), and one whose cost is
    /// more than {T} ([`FaceFacts::has_mana_beyond_tap`]). It also holds start your engines!
    /// ([`FaceFacts::starts_engines`]), for which `flags` has no bit left, whether it has a
    /// mana ability with {Q} ([`FaceFacts::untaps_for_mana`]), whether it makes restricted
    /// mana ([`FaceFacts::has_restricted_mana`]), and what it reads of the mana spent to cast it
    /// ([`FaceFacts::reads_colors_spent`], [`FaceFacts::reads_mana_spent`] and
    /// [`FaceFacts::reads_color_spent`]).
    mana_flags: u8,
    /// What its static abilities read as the layers apply that no layer writes.
    pub inputs: Inputs,
    /// A bit per [`AbilityIx`] of its activated abilities, and of the special actions taken of its
    /// card in a hand, which the same scan offers. A special action of a permanent is left out.
    activated: u64,
}

const _: () = assert!(std::mem::size_of::<FaceFacts>() == 16);

impl FaceFacts {
    /// No face: never read, as no object has it up.
    pub(super) const NONE: FaceFacts = FaceFacts {
        mana: ManaFace::Read { other: false },
        land_mana: 0,
        flags: 0,
        mana_flags: 0,
        inputs: Inputs::NONE,
        activated: 0,
    };

    /// Whether the face has a mana-changing ability ([`AbilityKind::ManaChange`]).
    #[inline]
    pub fn has_mana_change(self) -> bool {
        self.flags & MANA_CHANGE != 0
    }

    /// Whether a printed ability on this face supplies a layer effect.
    #[inline]
    pub fn has_layer_effect(self) -> bool {
        self.flags & LAYER_EFFECT != 0
    }

    /// Whether every printed static rule applies unconditionally to all players.
    #[inline]
    pub fn unconditional_rules_for_all(self) -> bool {
        self.flags & UNCONDITIONAL_RULES_FOR_ALL != 0
    }

    /// Whether the face has reconfigure (see [CR 301.5c]): "An Equipment that's also a creature
    /// can't equip a creature unless that Equipment has reconfigure".
    ///
    /// [CR 301.5c]: https://yawgatog.com/resources/magic-rules/#R3015c
    #[inline]
    pub fn reconfigures(self) -> bool {
        self.flags & RECONFIGURES != 0
    }

    /// Whether the face changes its own characteristics only outside the battlefield.
    #[inline]
    pub fn has_off_battlefield_static(self) -> bool {
        self.flags & OFF_BATTLEFIELD_STATIC != 0
    }

    /// Whether the face has daybound (`vellum_card`'s `Ability::daybound`), which the rules of
    /// day and night read of every permanent.
    #[inline]
    pub fn daybound(self) -> bool {
        self.flags & DAYBOUND != 0
    }

    /// Whether the face has nightbound (`vellum_card`'s `Ability::nightbound`).
    #[inline]
    pub fn nightbound(self) -> bool {
        self.flags & NIGHTBOUND != 0
    }

    /// Whether the face has start your engines! (`vellum_card`'s
    /// `Ability::start_your_engines`), which the state-based actions read of every permanent
    /// while a player has no speed.
    #[inline]
    pub fn starts_engines(self) -> bool {
        self.mana_flags & STARTS_ENGINES != 0
    }

    /// Whether a printed tap ability can produce more than one mana before replacements.
    #[inline]
    pub fn taps_for_multiple(self) -> bool {
        self.flags & TAPS_FOR_MULTIPLE != 0
    }

    /// Whether the face has a mana ability whose cost, its mana aside, is more than {T} alone:
    /// one that sacrifices its source ([`super::is_consumed`]), one without {T}, which a tapped
    /// permanent may still activate, or an outlet ([`crate::table::outlet_part`]). One activated
    /// only as an instant ([`super::is_instant_mana`]) counts whatever its cost, so this says of
    /// every ability that priority offers apart from the solver's plans. The mana solver reads a permanent's abilities for one of those only where this, or an ability
    /// from elsewhere than its face, says it may have one.
    #[inline]
    pub fn has_mana_beyond_tap(self) -> bool {
        self.mana_flags & MANA_BEYOND_TAP != 0
    }

    /// Whether the face has a mana ability with {Q} in its cost
    /// ([`super::is_untap_with_mana_price`]), which only a tapped source may activate. The mana
    /// solver reads a tapped permanent's abilities for one only where this says so.
    #[inline]
    pub fn untaps_for_mana(self) -> bool {
        self.mana_flags & UNTAP_MANA != 0
    }

    /// Whether the face has a `{T}` mana ability whose mana is restricted (`Ability::spend`).
    #[inline]
    pub fn has_restricted_mana(self) -> bool {
        self.mana_flags & RESTRICTED_MANA != 0
    }

    /// Whether the face reads the number of colors of mana spent to cast it
    /// ([`PaidAmount::ColorsSpent`]) in any of its abilities, or has sunburst, whose counters count
    /// them as the permanent enters ([`Rewrite::Sunburst`]).
    #[inline]
    pub fn reads_colors_spent(self) -> bool {
        self.mana_flags & READS_COLORS_SPENT != 0
    }

    /// Whether the face reads the total mana spent to cast it ([`PaidAmount::ManaSpent`] of
    /// [`Objects::This`]) or specific mana spent ([`Condition::SpentMana`]), in any of its
    /// abilities.
    #[inline]
    pub fn reads_mana_spent(self) -> bool {
        self.mana_flags & READS_MANA_SPENT != 0
    }

    /// Whether the face checks how much mana of a color was spent to cast it
    /// ([`Condition::SpentMana`]), in any of its abilities.
    #[inline]
    pub fn reads_color_spent(self) -> bool {
        self.mana_flags & READS_COLOR_SPENT != 0
    }

    /// Whether the face has a mana ability that does more than add its mana ([`is_costly`]).
    #[inline]
    pub fn has_costly_mana(self) -> bool {
        self.mana_flags & COSTLY_MANA != 0
    }

    /// Whether it has an activated ability (see [CR 602.1]): "Activated abilities have a cost and an
    /// effect."
    ///
    /// [CR 602.1]: https://yawgatog.com/resources/magic-rules/#R6021
    #[inline]
    pub fn activates(self) -> bool {
        self.activated != 0
    }

    /// Its activated abilities, in the face's order.
    #[inline]
    pub fn activated(self) -> impl Iterator<Item = AbilityIx> {
        Self::ability_indices(self.activated)
    }

    #[inline]
    fn ability_indices(mut left: u64) -> impl Iterator<Item = AbilityIx> {
        std::iter::from_fn(move || {
            (left != 0).then(|| {
                let i = u8::try_from(left.trailing_zeros()).expect("an ability bit fits in u8");
                left &= left - 1;
                AbilityIx::new(i)
            })
        })
    }

    /// Out of line: [`super::GameTable::facts`] is inlined into the engine's scans of every
    /// permanent, and this is its rare path (a face past the second, or face down). Inlined
    /// there it costs the rollout benchmark 1.6% of its instructions.
    #[inline(never)]
    pub(super) fn of(face: &Face) -> FaceFacts {
        assert!(face.abilities.len() <= 64, "a face of at most 64 abilities");
        let mut facts = FaceFacts {
            mana: ManaFace::of(face),
            land_mana: land_mana(face, &Words::NONE),
            flags: UNCONDITIONAL_RULES_FOR_ALL,
            mana_flags: if face.abilities.iter().any(is_costly) {
                COSTLY_MANA
            } else {
                0
            },
            inputs: Inputs::of(face),
            activated: 0,
        };
        for (i, a) in face.abilities.iter().enumerate() {
            facts.mana_flags |= reads_of_mana_spent(a);
            if a.kind() == AbilityKind::Activated && !a.is_special_action_of_a_permanent() {
                facts.activated |= 1 << i;
            }
            if a.kind() == AbilityKind::ManaChange {
                facts.flags |= MANA_CHANGE;
            }
            if is_tap_for_mana(a) && a.spend().is_some() {
                facts.mana_flags |= RESTRICTED_MANA;
            }
            if a.is_reconfigure() {
                facts.flags |= RECONFIGURES;
            }
            if a.is_daybound() {
                facts.flags |= DAYBOUND;
            }
            if a.is_nightbound() {
                facts.flags |= NIGHTBOUND;
            }
            if a.is_start_your_engines() {
                facts.mana_flags |= STARTS_ENGINES;
            }
            if a.kind() == AbilityKind::Mana
                && (a.cost().parts() != [vellum_card::CostPart::TAP]
                    || a.is_for_chosen_player()
                    || super::is_instant_mana(a))
            {
                facts.mana_flags |= MANA_BEYOND_TAP;
            }
            if super::is_untap_with_mana_price(a) {
                facts.mana_flags |= UNTAP_MANA;
            }
            if a.kind() == AbilityKind::Mana
                && a.cost().does(vellum_card::CostAction::Tap)
                && (a.produces().amount > 1
                    || match a.product() {
                        [] => false,
                        [term] => !matches!(term.amount, Amount::Fixed(0 | 1)),
                        [_, _, ..] => true,
                    })
            {
                facts.flags |= TAPS_FOR_MULTIPLE;
            }
            if a.kind() == AbilityKind::Static
                && a.rule().is_some_and(|rule| {
                    rule.players != Players::EachPlayer
                        || a.condition().is_some()
                        || a.designation() != Designation::None
                })
            {
                facts.flags &= !UNCONDITIONAL_RULES_FOR_ALL;
            }
            // One that works elsewhere has no effect while its object is a permanent.
            if let Some(layer) = a.layer()
                && a.zones().contains(vellum_card::Zone::Battlefield)
            {
                facts.flags |= LAYER_EFFECT;
                if layer.is_off_battlefield_self_static() || a.defines_own_subtypes() {
                    facts.flags |= OFF_BATTLEFIELD_STATIC;
                }
            }
        }
        facts
    }
}

/// The bits of `FaceFacts::mana_flags` for what `ability` reads of the mana spent to cast the
/// spell its face is.
fn reads_of_mana_spent(ability: &Ability) -> u8 {
    let mut reads = 0;
    ability.walk(&mut |node| {
        if matches!(node, Node::Amount(Amount::Paid(PaidAmount::ColorsSpent))) {
            reads |= READS_COLORS_SPENT;
        }
        if matches!(
            node,
            Node::Amount(Amount::Paid(PaidAmount::ManaSpent(Objects::This)))
        ) {
            reads |= READS_MANA_SPENT;
        }
        if matches!(
            node,
            Node::Condition(Condition::SpentMana(_))
                | Node::Amount(Amount::Paid(PaidAmount::ColorSpent(..)))
        ) {
            reads |= READS_MANA_SPENT | READS_COLOR_SPENT;
        }
    });
    if (ability.replacement()).is_some_and(|replaced| replaced.rewrite == Rewrite::Sunburst) {
        reads |= READS_COLORS_SPENT;
    }
    reads
}

impl FaceFacts {
    /// [`FaceFacts::of`] in a game with `capabilities`. Where a static ability can raise what a
    /// mana ability costs ([`Capability::ActivationTax`]), a permanent's mana may have a price
    /// that its face doesn't say, so no face is a plain source: the solver reads each
    /// permanent, and plans in sequence only those whose abilities cost more.
    pub(super) fn in_game(face: &Face, capabilities: Capabilities) -> FaceFacts {
        let mut facts = FaceFacts::of(face);
        if capabilities.contains(Capability::ActivationTax)
            && let ManaFace::Plain { other, .. } = facts.mana
        {
            facts.mana = ManaFace::Read { other };
        }
        facts
    }
}

/// The facts of the first two faces of each card of a game with `capabilities`.
pub(super) fn of_cards(defs: &[&CardDef], capabilities: Capabilities) -> Vec<[FaceFacts; 2]> {
    let of = |def: &CardDef, i: usize| {
        (def.faces.get(i)).map_or(FaceFacts::NONE, |face| {
            FaceFacts::in_game(face, capabilities)
        })
    };
    defs.iter().map(|def| [of(def, 0), of(def, 1)]).collect()
}

/// The abilities that the designation pass handles, in a game with any.
#[derive(Clone, Debug, Default)]
pub(super) struct Designated {
    /// The abilities of each card's first two faces whose presence depends on a Class level, a
    /// solved Case, a harnessed permanent, max speed or an anchor word.
    by_face: Vec<[u64; 2]>,
    /// The anchor words of the game's faces, each numbered by its place here.
    anchors: Vec<Anchor>,
}

/// An anchor word of a face ([`Face::anchors`]).
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    def: &'static CardDef,
    face: FaceIx,
    /// Its place in the face's list.
    word: u8,
}

impl Anchor {
    /// The word itself: "Sultai".
    pub fn word(self) -> &'static str {
        self.face().anchors[usize::from(self.word)]
    }

    /// The face that lists it.
    fn face(self) -> &'static Face {
        self.def.face(self.face)
    }

    /// The card and face that list the word, and its place in the face's list, from which
    /// `vellum_card_text::render_anchor` writes the word with the abilities it gives.
    pub fn printed_at(self) -> (&'static CardDef, FaceIx, u8) {
        (self.def, self.face, self.word)
    }

    /// Whether `ability` is one of the face's own that this word marks (see [CR 607.2m]): the choice
    /// and the abilities after the words are linked, so an ability of another card with a word at
    /// the same place is not one.
    ///
    /// [CR 607.2m]: https://yawgatog.com/resources/magic-rules/#R6072m
    pub fn marks(self, ability: &Ability) -> bool {
        ability.designation() == Designation::Anchor(self.word)
            && (self.face().abilities.as_ptr_range()).contains(&std::ptr::from_ref(ability))
    }
}

/// Index only games with abilities that the designation pass handles.
pub(super) fn designated_by_face(
    defs: &[&'static CardDef],
    capabilities: Capabilities,
) -> Designated {
    let words = |&def: &&'static CardDef| {
        def.face_ixs().flat_map(move |face| {
            (0u8..)
                .zip(def.face(face).anchors)
                .map(move |(word, _)| Anchor { def, face, word })
        })
    };
    // A face may list words that mark no ability, for each player to choose one
    // ([`vellum_card::ChosenKind::WordOfEach`]).
    let anchors = defs.iter().flat_map(words).collect();
    if !capabilities.contains(Capability::DesignatedAbilities) {
        return Designated {
            anchors,
            ..Designated::default()
        };
    }
    Designated {
        by_face: (defs.iter())
            .map(|def| std::array::from_fn(|i| def.faces.get(i).map_or(0, designated)))
            .collect(),
        anchors,
    }
}

fn designated(face: &Face) -> u64 {
    face.abilities.iter().enumerate().fold(0, |mask, (i, a)| {
        if matches!(
            a.designation(),
            Designation::AtLevel(_)
                | Designation::Solved
                | Designation::Infinity
                | Designation::MaxSpeed
                | Designation::Anchor(_)
        ) {
            mask | (1 << i)
        } else {
            mask
        }
    })
}

/// What priority can rule out before checking individual faces. A card may have
/// more than one face with a spell or an activated ability.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PriorityFacts {
    sorcery: bool,
    instant: bool,
    activations: ZoneSet,
}

pub(super) fn priority_facts(defs: &[&CardDef]) -> (Vec<PriorityFacts>, ZoneSet) {
    let facts: Vec<_> = defs.iter().map(|def| PriorityFacts::of(def)).collect();
    let zones = facts
        .iter()
        .fold(ZoneSet::NONE, |zones, card| zones.union(card.activations));
    (facts, zones)
}

impl PriorityFacts {
    fn of(def: &CardDef) -> Self {
        let mut facts = Self::default();
        for face in def.faces {
            if face.playable() && !face.types.intersects(Types::LAND) {
                facts.sorcery = true;
                facts.instant |= face.types.intersects(Types::INSTANT)
                    || face.keywords.contains(Keywords::FLASH);
            }
            for ability in face.abilities {
                if ability.kind() == AbilityKind::Activated {
                    facts.activations = facts.activations.union(ability.zones());
                }
            }
        }
        facts
    }
}

impl GameTable {
    /// Whether a spell of the face `face` of the card at `card` remembers the colors of mana spent
    /// to cast it: the face counts them itself, a card asks about any spell's
    /// ([`Capability::ColorsSpentOnAnySpell`]), or it is a permanent spell in a game where a card
    /// gives spells sunburst ([`Capability::GrantsSunburst`]). A spell gains sunburst from an
    /// ability that triggers as it becomes cast, after its costs are paid (see [CR 601.2i]).
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    #[inline]
    pub fn remembers_colors_spent(&self, card: impl CardId, face: FaceIx) -> bool {
        self.facts(card, face).reads_colors_spent()
            || self.can(Capability::ColorsSpentOnAnySpell)
            || (self.can(Capability::GrantsSunburst)
                && self.def(card).face(face).types.intersects(Types::PERMANENT))
    }

    /// Whether any card in this game has a printed activation in `zone` (see CR 113.6b).
    /// Granted abilities and exceptions are checked separately, as for [`Self::activates_in`].
    #[inline]
    pub fn any_activates_in(&self, zone: Zone) -> bool {
        self.activation_zones.contains(zone)
    }

    /// Whether any face has an activated ability that functions in `zone` (see CR 113.6b).
    /// The caller checks granted abilities and exceptions such as plotting from a library.
    #[inline]
    pub fn activates_in(&self, card: DefinitionKey<impl CardId>, zone: Zone) -> bool {
        self.priority[card.index()].activations.contains(zone)
    }

    /// Whether any face passes the ordinary timing check. The caller checks for
    /// special ways to cast the card and effects that change its timing.
    #[inline]
    pub fn has_timely_face(&self, card: impl CardId, sorcery_timing: bool) -> bool {
        let timing = self.priority[card.index()];
        if sorcery_timing {
            timing.sorcery
        } else {
            timing.instant
        }
    }

    /// The anchor word numbered `n` in this game ([`crate::chosen::ChosenValue::Anchor`]).
    pub fn anchor(&self, n: u8) -> Option<Anchor> {
        self.designated.anchors.get(usize::from(n)).copied()
    }

    /// How many anchor words the faces of this game's cards list, as many as a byte numbers.
    pub fn anchor_count(&self) -> u8 {
        u8::try_from(self.designated.anchors.len()).unwrap_or(u8::MAX)
    }

    /// The numbers of the anchor words `face` lists, in the order printed.
    pub fn anchors_of(&self, face: &Face) -> impl Iterator<Item = u8> {
        (0..self.anchor_count())
            .zip(&self.designated.anchors)
            .filter(|(_, anchor)| std::ptr::eq(anchor.face(), face))
            .map(|(n, _)| n)
    }

    /// The abilities whose presence depends on a Class level, a solved Case, a
    /// harnessed permanent, max speed or an anchor word, in
    /// face order.
    #[inline]
    pub fn designated_abilities(
        &self,
        card: impl CardId,
        face: FaceIx,
    ) -> Option<impl Iterator<Item = AbilityIx>> {
        let indexed = self.designated.by_face.get(card.index())?;
        let mask = indexed
            .get(usize::from(face.get()))
            .copied()
            .unwrap_or_else(|| designated(self.def(card).face(face)));
        (mask != 0).then(|| FaceFacts::ability_indices(mask))
    }
}
