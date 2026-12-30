//! [`TriggeredAbility`]: which triggered ability of a card a stack entry, a waiting trigger or a
//! delayed trigger names.
//!
//! Implements: none. Names triggered abilities in one byte.

use vellum_card::{AbilityIx, CastingIx, Castings, FaceAbility, GrantIx};

#[cfg(doc)]
use crate::layout::Small;

/// A triggered ability's identity in one byte, as the stack and waiting triggers store it.
/// The face's own abilities occupy 0 through 63. Grants start at 128, as in
/// [`FaceAbility::number`]. The space between them holds delayed abilities from casting
/// options, by index in the face's casting options, and, at its top, nine abilities that no face
/// lists: that of a madness a rule change gave the card ([`TriggeredAbility::given_madness`]),
/// that of a miracle an effect gave the card ([`TriggeredAbility::given_miracle`]),
/// those of a replicate and a storm that an effect gave the spell
/// ([`TriggeredAbility::given_replicate`], [`TriggeredAbility::given_storm`]), and five delayed
/// ones, the return of a spell exiled as it resolved
/// ([`TriggeredAbility::exiled_spell_return`]), a rebound's that an effect gave the spell
/// ([`TriggeredAbility::given_rebound`]), a warp's that a rule change gave the card
/// ([`TriggeredAbility::given_warp`]), a blitz's that a rule change gave the spell
/// ([`TriggeredAbility::given_blitz`]), the exile of myriad's tokens
/// ([`TriggeredAbility::myriad_exile`]) and the one earthbend creates
/// ([`TriggeredAbility::earthbend`]).
/// Two bytes in each record would cost a [`Small`] state 312 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TriggeredAbility(u8);

const _: () = assert!(
    (TriggeredAbility::CASTING_START as usize) + Castings::MOST
        <= TriggeredAbility::GIVEN_BLITZ as usize
);

/// An activated ability is named as a triggered one is, by the number its face gives it, where a
/// memo holds which ability it is about ([`crate::memos::Memo::ModeChosen`]).
impl From<FaceAbility> for TriggeredAbility {
    #[inline]
    fn from(ability: FaceAbility) -> TriggeredAbility {
        TriggeredAbility::of(ability)
    }
}

impl TriggeredAbility {
    const CASTING_START: u8 = 64;
    /// Above every casting option's delayed ability (`Castings::MOST` of them) and below the
    /// grants, so no face's own number can be it.
    const EARTHBEND: u8 = 127;
    const GIVEN_WARP: u8 = 126;
    const GIVEN_REBOUND: u8 = 125;
    const GIVEN_MADNESS: u8 = 124;
    const EXILED_SPELL_RETURN: u8 = 123;
    const GIVEN_REPLICATE: u8 = 122;
    const MYRIAD_EXILE: u8 = 121;
    const GIVEN_STORM: u8 = 120;
    const GIVEN_MIRACLE: u8 = 119;
    const MOBILIZE_SACRIFICE: u8 = 118;
    const GIVEN_CASCADE: u8 = 117;
    const GIVEN_BLITZ: u8 = 116;

    /// The delayed triggered ability that returns the card of a spell an effect exiled as it
    /// resolved (see CR 603.7). It is [`vellum_card::Ability::exiled_spell_return`], whatever the
    /// card.
    pub const fn exiled_spell_return() -> TriggeredAbility {
        TriggeredAbility(Self::EXILED_SPELL_RETURN)
    }

    /// The delayed triggered ability earthbend creates (see CR 701.66a): "When that land dies
    /// or is put into exile, return it to the battlefield tapped under your control." It is
    /// [`vellum_card::EARTHBEND_RETURN`], whatever the card that earthbent.
    pub const fn earthbend() -> TriggeredAbility {
        TriggeredAbility(Self::EARTHBEND)
    }

    /// Whether this is [`TriggeredAbility::earthbend`].
    #[inline]
    pub const fn is_earthbend(self) -> bool {
        self.0 == Self::EARTHBEND
    }

    /// The delayed triggered ability of a spell cast for a warp cost that a rule change gave its
    /// card (see CR 702.185a). It is [`vellum_card::Ability::warp`], whatever the card.
    pub const fn given_warp() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_WARP)
    }

    /// Whether this is [`TriggeredAbility::given_warp`].
    #[inline]
    pub const fn is_given_warp(self) -> bool {
        self.0 == Self::GIVEN_WARP
    }

    /// The delayed triggered ability of a spell cast for a blitz cost that a rule change gave it
    /// (see CR 702.152a). It is [`vellum_card::Ability::BLITZ_SACRIFICE`], whatever the card.
    pub const fn given_blitz() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_BLITZ)
    }

    /// Whether this is [`TriggeredAbility::given_blitz`].
    #[inline]
    pub const fn is_given_blitz(self) -> bool {
        self.0 == Self::GIVEN_BLITZ
    }

    /// The delayed triggered ability of a spell to which an effect gave rebound (see
    /// CR 702.88a). It is [`vellum_card::Ability::rebound`], whatever the card.
    pub const fn given_rebound() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_REBOUND)
    }

    /// Whether this is [`TriggeredAbility::given_rebound`].
    #[inline]
    pub const fn is_given_rebound(self) -> bool {
        self.0 == Self::GIVEN_REBOUND
    }

    /// The triggered ability of a card exiled by the madness that a rule change gave it (see
    /// CR 702.35a). It is [`vellum_card::GIVEN_MADNESS_CAST`], whatever the card.
    pub const fn given_madness() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_MADNESS)
    }

    /// Whether this is [`TriggeredAbility::given_madness`].
    #[inline]
    pub const fn is_given_madness(self) -> bool {
        self.0 == Self::GIVEN_MADNESS
    }

    /// The triggered ability of a spell paid with a replicate cost that a rule change gave it
    /// (see CR 702.56a). It is [`vellum_card::Ability::replicate`], whatever the card.
    pub const fn given_replicate() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_REPLICATE)
    }

    /// Whether this is [`TriggeredAbility::given_replicate`].
    #[inline]
    pub const fn is_given_replicate(self) -> bool {
        self.0 == Self::GIVEN_REPLICATE
    }

    /// The delayed triggered ability myriad creates (see CR 702.116a): "exile the tokens at end of
    /// combat." It is [`vellum_card::MYRIAD_EXILE`], whatever the card that has myriad.
    pub const fn myriad_exile() -> TriggeredAbility {
        TriggeredAbility(Self::MYRIAD_EXILE)
    }

    /// Whether this is [`TriggeredAbility::myriad_exile`].
    #[inline]
    pub const fn is_myriad_exile(self) -> bool {
        self.0 == Self::MYRIAD_EXILE
    }

    /// The delayed triggered ability a granted mobilize ability creates (see CR 702.181a):
    /// "Sacrifice them at the beginning of the next end step." It is
    /// [`vellum_card::MOBILIZE_SACRIFICE`], whatever the card that had mobilize.
    pub const fn mobilize_sacrifice() -> TriggeredAbility {
        TriggeredAbility(Self::MOBILIZE_SACRIFICE)
    }

    /// Whether this is [`TriggeredAbility::mobilize_sacrifice`].
    #[inline]
    pub const fn is_mobilize_sacrifice(self) -> bool {
        self.0 == Self::MOBILIZE_SACRIFICE
    }

    /// The triggered ability of a spell that an effect gave storm as it was cast (see CR 702.40a).
    /// It is [`vellum_card::Ability::storm`], whatever the card.
    pub const fn given_storm() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_STORM)
    }

    /// Whether this is [`TriggeredAbility::given_storm`].
    #[inline]
    pub const fn is_given_storm(self) -> bool {
        self.0 == Self::GIVEN_STORM
    }

    /// The triggered ability of a spell that an effect gave cascade as it was cast (see
    /// CR 702.85a). It is [`vellum_card::Ability::cascade`], whatever the card.
    pub const fn given_cascade() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_CASCADE)
    }

    /// Whether this is [`TriggeredAbility::given_cascade`].
    #[inline]
    pub const fn is_given_cascade(self) -> bool {
        self.0 == Self::GIVEN_CASCADE
    }

    /// The triggered ability of a card revealed for the miracle that an effect gave it (see
    /// CR 702.94a). It is [`vellum_card::GIVEN_MIRACLE_CAST`], whatever the card. The amount it
    /// carries ([`super::TriggerInfo::amount`]) is the number of its cost among the game's grants
    /// ([`vellum_card::KeyedGrants::miracles`]).
    pub const fn given_miracle() -> TriggeredAbility {
        TriggeredAbility(Self::GIVEN_MIRACLE)
    }

    /// Whether this is [`TriggeredAbility::given_miracle`].
    #[inline]
    pub const fn is_given_miracle(self) -> bool {
        self.0 == Self::GIVEN_MIRACLE
    }

    /// The ability the face's casting option at `option` supplies: a delayed ability it
    /// creates on resolution, or one that triggers as the spell is cast. Past the options the face
    /// lists, that of an option a rule change gave the spell ([`vellum_card::Castings::granted`]).
    pub const fn from_casting(option: CastingIx) -> TriggeredAbility {
        assert!((option.get() as usize) < Castings::MOST);
        TriggeredAbility(Self::CASTING_START + option.get())
    }

    /// The identifier used by the stack view and trigger-order decisions.
    pub const fn number(self) -> u8 {
        self.0
    }

    /// `ability` in one byte.
    #[inline]
    pub const fn of(ability: FaceAbility) -> TriggeredAbility {
        TriggeredAbility(ability.number())
    }

    /// The face's own ability at `index`.
    #[inline]
    pub const fn own(index: AbilityIx) -> TriggeredAbility {
        TriggeredAbility::of(FaceAbility::Own(index))
    }

    /// The triggered ability the reference names on `face`.
    #[inline]
    pub fn of_face(self, face: &'static vellum_card::Face) -> &'static vellum_card::Ability {
        if self.0 < Self::CASTING_START {
            &face.abilities[usize::from(self.0)]
        } else if self.0 == 128 | vellum_card::GRANTED_ENCORE_IX.get() {
            &vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE
        } else if self.0 & 128 != 0 {
            &face.grants[usize::from(self.0 & 127)]
        } else {
            self.casting_trigger(face)
        }
    }

    #[cold]
    #[inline(never)]
    fn casting_trigger(self, face: &'static vellum_card::Face) -> &'static vellum_card::Ability {
        if self.is_earthbend() {
            return &vellum_card::EARTHBEND_RETURN;
        }
        if self.is_given_warp() {
            return const { &vellum_card::Ability::warp() };
        }
        if self.is_given_blitz() {
            return const { &vellum_card::Ability::BLITZ_SACRIFICE };
        }
        if self.is_given_madness() {
            return &vellum_card::GIVEN_MADNESS_CAST;
        }
        if self.is_given_miracle() {
            return &vellum_card::GIVEN_MIRACLE_CAST;
        }
        if self.is_given_rebound() {
            return const { &vellum_card::Ability::rebound() };
        }
        if self.0 == Self::EXILED_SPELL_RETURN {
            return const { &vellum_card::Ability::exiled_spell_return() };
        }
        if self.is_given_replicate() {
            return const { &vellum_card::Ability::replicate() };
        }
        if self.is_myriad_exile() {
            return &vellum_card::MYRIAD_EXILE;
        }
        if self.is_mobilize_sacrifice() {
            return &vellum_card::MOBILIZE_SACRIFICE;
        }
        if self.is_given_storm() {
            return const { &vellum_card::Ability::storm() };
        }
        if self.is_given_cascade() {
            return const { &vellum_card::Ability::cascade() };
        }
        let option = CastingIx::new(self.0 - Self::CASTING_START);
        match face.casting_option(option).trigger() {
            Some((_, ability)) => ability,
            None => unreachable!("the casting option supplies the triggered ability"),
        }
    }

    /// The ability on the face, if this reference names an own or granted ability.
    #[inline]
    pub const fn face_ability(self) -> Option<FaceAbility> {
        if self.0 < Self::CASTING_START {
            Some(FaceAbility::Own(AbilityIx::new(self.0)))
        } else if self.0 & 128 != 0 {
            Some(FaceAbility::Grant(GrantIx::new(self.0 & 127)))
        } else {
            None
        }
    }
}
