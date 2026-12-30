//! Which keyword costs were paid for a spell ([`CastingKinds`]), as its cast triggers and the
//! permanent it becomes remember them.

use std::hash::{Hash, Hasher};

#[cfg(doc)]
use super::CastingOption;

/// Which keyword a [`CastingOption`] is, as an effect asks whether its cost was paid
/// ([`crate::Condition::Paid`]). New kinds go after the last one: a kind's place in this list
/// is its bit in [`CastingKinds::bits`], which a memo store indexes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastingKind {
    Kicker,
    /// The second kicker cost of a face with two distinct kicker costs
    /// ("Kicker [cost1] and/or [cost2]", [CR 702.33a](https://yawgatog.com/resources/magic-rules/#R70233a)).
    SecondKicker,
    Offspring,
    Impending,
    Overload,
    Evoke,
    Alternative,
    /// Escape, as "it escaped" asks ([CR 702.138b]): "A spell or permanent 'escaped' if that
    /// spell or the spell that became that permanent as it resolved was cast from a graveyard
    /// with an escape ability."
    ///
    /// [CR 702.138b]: https://yawgatog.com/resources/magic-rules/#R702138b
    Escape,
    Mutate,
    Dash,
    Warp,
    Miracle,
    /// A printed flashback cost ([`CastingOption::Flashback`]).
    Flashback,
    Replicate,
    /// Madness, as "its madness cost was paid" asks (Avacyn's Judgment, Grave Scrabbler).
    Madness,
    /// Blitz, as "its blitz cost was paid" asks (Tenacious Underdog, Jaxis, the Troublemaker).
    Blitz,
    /// Foretell, as "it was foretold" asks (Haunting Voyage, Poison the Cup).
    Foretell,
    /// Bargain, an additional cost, as "it was bargained" asks (Beseech the Mirror, Candy
    /// Grapple).
    Bargain,
    /// Gift, an additional cost, as "the gift was promised" asks ([`CastingOption::Gift`]):
    /// Scrapshooter, Crumb and Get It.
    Gift,
    /// Spectacle, as "its spectacle cost was paid" asks. An alternative cost kept as a code of
    /// the second byte: casting holds the one-alternative rule, not this encoding.
    Spectacle,
    /// Surge, as "its surge cost was paid" asks. An alternative cost kept as a code of the
    /// second byte.
    Surge,
    /// Web-slinging, as "it was cast using web-slinging" asks. An alternative cost kept as a
    /// code of the second byte.
    WebSlinging,
    /// Sneak, as "its sneak cost was paid" asks. An alternative cost kept as a code of the
    /// second byte.
    Sneak,
    /// Collecting evidence, an additional cost, as "evidence was collected" asks.
    Evidence,
    /// An additional cost no keyword names, as "this spell's additional cost was paid" asks
    /// ([`CastingOption::Additional`]).
    Additional,
    /// Mayhem, as "this spell's mayhem cost was paid" asks (Sandman's Quicksand).
    Mayhem,
    /// Freerunning, as "its freerunning cost was paid" asks. An alternative cost kept as a code
    /// of the second byte.
    Freerunning,
    /// The spell was cast for its awaken cost.
    Awaken,
    /// The spell was cast from a graveyard for an alternative cost that no keyword names, as "you
    /// may cast this card from your graveyard by paying [cost] rather than paying its mana cost.
    /// If you do" asks ([`CastingOption::FromGraveyardAlt`]). Worldheart Phoenix.
    FromGraveyard,
    /// Prowl, as "its prowl cost was paid" asks (Latchkey Faerie). An alternative cost kept as a
    /// code of the second byte.
    Prowl,
    /// Teamwork, an additional cost, as "this spell was cast using teamwork" asks
    /// ([`CastingOption::Teamwork`]).
    Teamwork,
    /// More Than Meets the Eye ([`CastingOption::MoreThanMeetsTheEye`]): the spell was cast
    /// converted for that cost. An alternative cost kept as a code of the second byte.
    MoreThanMeetsTheEye,
    /// Emerge, as "if this creature's emerge cost was paid" asks (Adipose Offspring): the spell was
    /// cast for an emerge cost, printed or given ([`crate::ReducingKeyword::Emerge`]). An
    /// alternative cost kept as a code of the second byte.
    Emerge,
}

impl CastingKind {
    /// Every kind, in the order of the list.
    pub const ALL: [CastingKind; 33] = [
        CastingKind::Kicker,
        CastingKind::SecondKicker,
        CastingKind::Offspring,
        CastingKind::Impending,
        CastingKind::Overload,
        CastingKind::Evoke,
        CastingKind::Alternative,
        CastingKind::Escape,
        CastingKind::Mutate,
        CastingKind::Dash,
        CastingKind::Warp,
        CastingKind::Miracle,
        CastingKind::Flashback,
        CastingKind::Replicate,
        CastingKind::Madness,
        CastingKind::Blitz,
        CastingKind::Foretell,
        CastingKind::Bargain,
        CastingKind::Gift,
        CastingKind::Spectacle,
        CastingKind::Surge,
        CastingKind::WebSlinging,
        CastingKind::Sneak,
        CastingKind::Evidence,
        CastingKind::Additional,
        CastingKind::Mayhem,
        CastingKind::Freerunning,
        CastingKind::Awaken,
        CastingKind::FromGraveyard,
        CastingKind::Prowl,
        CastingKind::Teamwork,
        CastingKind::MoreThanMeetsTheEye,
        CastingKind::Emerge,
    ];

    /// This kind's position in the list of remembered casting costs.
    pub const fn index(self) -> u8 {
        self as u8
    }
}

/// Where a [`CastingKind`] is kept in [`CastingKinds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Encoding {
    /// An additional cost, a bit of the first byte.
    Additional(u8),
    /// The one alternative cost, a code from 1 in bits 3 to 6 of the first byte.
    Alternative(u8),
    /// An additional cost, a bit of the second byte.
    Extra(u8),
    /// An alternative cost, a code from 1 in bits 2 to 5 of the second byte. A spell has at
    /// most one of them ([`CastingKinds`] says why).
    ExtraAlternative(u8),
    /// An additional cost, a code from 1 in bits 6 and 7 of the second byte. The card check
    /// refuses a face with two of them.
    OneOf(u8),
}

/// Where each kind is kept. The first byte is the one a cast trigger's controller stores
/// (`vellum_kernel`'s `AbilityController`), so its kinds and codes never move.
const fn encoding(kind: CastingKind) -> Encoding {
    match kind {
        CastingKind::Kicker => Encoding::Additional(0),
        CastingKind::SecondKicker => Encoding::Additional(1),
        CastingKind::Offspring => Encoding::Additional(2),
        CastingKind::Replicate => Encoding::Additional(7),
        CastingKind::Impending => Encoding::Alternative(1),
        CastingKind::Overload => Encoding::Alternative(2),
        CastingKind::Evoke => Encoding::Alternative(3),
        CastingKind::Alternative => Encoding::Alternative(4),
        CastingKind::Escape => Encoding::Alternative(5),
        CastingKind::Mutate => Encoding::Alternative(6),
        CastingKind::Dash => Encoding::Alternative(7),
        CastingKind::Warp => Encoding::Alternative(8),
        CastingKind::Miracle => Encoding::Alternative(9),
        CastingKind::Flashback => Encoding::Alternative(10),
        CastingKind::Madness => Encoding::Alternative(11),
        CastingKind::Blitz => Encoding::Alternative(12),
        CastingKind::Foretell => Encoding::Alternative(13),
        CastingKind::Mayhem => Encoding::Alternative(14),
        CastingKind::Bargain => Encoding::Extra(0),
        CastingKind::Gift => Encoding::Extra(1),
        CastingKind::Spectacle => Encoding::ExtraAlternative(1),
        CastingKind::Surge => Encoding::ExtraAlternative(2),
        CastingKind::WebSlinging => Encoding::ExtraAlternative(4),
        CastingKind::Sneak => Encoding::ExtraAlternative(8),
        CastingKind::Freerunning => Encoding::ExtraAlternative(3),
        CastingKind::Awaken => Encoding::ExtraAlternative(5),
        CastingKind::FromGraveyard => Encoding::ExtraAlternative(6),
        CastingKind::Prowl => Encoding::ExtraAlternative(7),
        CastingKind::MoreThanMeetsTheEye => Encoding::ExtraAlternative(9),
        CastingKind::Emerge => Encoding::ExtraAlternative(10),
        CastingKind::Evidence => Encoding::OneOf(1),
        CastingKind::Additional => Encoding::OneOf(2),
        CastingKind::Teamwork => Encoding::OneOf(3),
    }
}

/// The kind whose alternative code is the index, found from [`encoding`] at compile time.
const BY_CODE: [Option<CastingKind>; 16] = {
    let mut by_code = [None; 16];
    let mut i = 0;
    while i < CastingKind::ALL.len() {
        if let Encoding::Alternative(code) = encoding(CastingKind::ALL[i]) {
            assert!(code >= 1 && code < 16 && by_code[code as usize].is_none());
            by_code[code as usize] = Some(CastingKind::ALL[i]);
        }
        i += 1;
    }
    by_code
};

/// Every code of the second byte's alternative costs is one of its own, and fits its four bits.
const _: () = {
    let mut taken: u16 = 0;
    let mut i = 0;
    while i < CastingKind::ALL.len() {
        if let Encoding::ExtraAlternative(code) = encoding(CastingKind::ALL[i]) {
            assert!(code >= 1 && code < 16 && taken & (1 << code) == 0);
            taken |= 1 << code;
        }
        i += 1;
    }
};

/// The largest alternative code a kind has.
const LARGEST_CODE: u8 = {
    let mut largest = 0;
    let mut code: u8 = 0;
    while code < 16 {
        if BY_CODE[code as usize].is_some() {
            largest = code;
        }
        code += 1;
    }
    largest
};

/// The kinds of cost paid for one spell, as its cast triggers and the permanent it becomes
/// remember them. In the first byte, bits 0 to 2 are kicker, the second kicker and
/// offspring, bit 7 is replicate, and bits 3 to 6 hold the code of the one alternative cost
/// paid, if any (see CR 118.9a): "Only one alternative cost can be applied to any one spell
/// as it's being cast." The second byte holds the later kinds: bit 0 is bargain, 1 gift, bits 6
/// and 7 hold one code for three additional costs of which no face has two (1 evidence, 2 a cost no
/// keyword names, 3 teamwork), since a permanent's memo of its costs has room for two bytes and all
/// their bits are taken, and bits 2 to 5 hold one code for the later
/// alternative costs: 1 spectacle, 2 surge, 3 freerunning, 4 web-slinging, 5 awaken,
/// 6 a cost paid from a graveyard that no keyword names, 7 prowl, 8 sneak, 9 More Than Meets the Eye and 10 emerge. Codes 1, 2, 4 and 8 are the bits those kinds had when each had a bit of its own, so no
/// saved value changed. Casting, not this encoding, lets a spell use only one alternative cost
/// ([`CastingOption::is_alternative`]). Alternative code 15 is never used: with the additional bits set, it would reach
/// the code `vellum_kernel`'s `AbilityController` keeps for a transformed source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastingKinds([u8; 2]);

const _: () = assert!(size_of::<CastingKinds>() == 2 && align_of::<CastingKinds>() == 1);
const _: () = assert!(LARGEST_CODE < 15);

/// The first byte as the one-byte store hashed it, and the second only when it has a kind,
/// so that every spell cast without a kind of the second byte hashes as it did before.
impl Hash for CastingKinds {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0[0].hash(h);
        if self.0[1] != 0 {
            self.0[1].hash(h);
        }
    }
}

impl CastingKinds {
    pub const NONE: CastingKinds = CastingKinds([0; 2]);

    const REPLICATE: u8 = 1 << 7;
    const ADDITIONAL_MASK: u8 = Self::REPLICATE | 0b111;
    const ALTERNATIVE_SHIFT: u8 = 3;
    /// The bits of the second byte that hold its alternative code, and where they start.
    const EXTRA_ALTERNATIVE_MASK: u8 = 0b1111 << Self::EXTRA_ALTERNATIVE_SHIFT;
    const EXTRA_ALTERNATIVE_SHIFT: u8 = 2;
    /// Where the code of the second byte's [`Encoding::OneOf`] starts, up to its last bit.
    const ONE_OF_SHIFT: u8 = 6;

    /// The largest value of [`CastingKinds::packed`] without replicate: every additional
    /// kind of the first byte and the largest alternative code.
    pub const MOST_PACKED_WITHOUT_REPLICATE: u8 = (LARGEST_CODE << Self::ALTERNATIVE_SHIFT) | 0b111;

    /// Records an additional cost or the single alternative cost.
    #[inline]
    #[must_use]
    pub const fn with(self, kind: CastingKind) -> CastingKinds {
        let [low, high] = self.0;
        match encoding(kind) {
            Encoding::Additional(bit) => CastingKinds([low | (1 << bit), high]),
            Encoding::Alternative(code) => {
                debug_assert!(self.alternative() == 0 || self.alternative() == code);
                let low = (low & Self::ADDITIONAL_MASK) | (code << Self::ALTERNATIVE_SHIFT);
                CastingKinds([low, high])
            }
            Encoding::Extra(bit) => CastingKinds([low, high | (1 << bit)]),
            Encoding::ExtraAlternative(code) => {
                debug_assert!(
                    Self::extra_alternative(high) == 0 || Self::extra_alternative(high) == code
                );
                let high = (high & !Self::EXTRA_ALTERNATIVE_MASK)
                    | (code << Self::EXTRA_ALTERNATIVE_SHIFT);
                CastingKinds([low, high])
            }
            Encoding::OneOf(code) => {
                debug_assert!(Self::one_of(high) == 0 || Self::one_of(high) == code);
                CastingKinds([low, high | (code << Self::ONE_OF_SHIFT)])
            }
        }
    }

    #[inline]
    pub const fn contains(self, kind: CastingKind) -> bool {
        match encoding(kind) {
            Encoding::Additional(bit) => self.0[0] & (1 << bit) != 0,
            Encoding::Alternative(code) => self.alternative() == code,
            Encoding::Extra(bit) => self.0[1] & (1 << bit) != 0,
            Encoding::ExtraAlternative(code) => Self::extra_alternative(self.0[1]) == code,
            Encoding::OneOf(code) => Self::one_of(self.0[1]) == code,
        }
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0[0] == 0 && self.0[1] == 0
    }

    /// Whether a kind of the second byte is among them: bargain, gift, spectacle, surge,
    /// freerunning, web-slinging, awaken, prowl, sneak, evidence, teamwork, or an additional cost or a cost paid from a
    /// graveyard that no keyword names.
    #[inline]
    pub const fn has_second_byte(self) -> bool {
        self.0[1] != 0
    }

    /// The kinds other than replicate, for a cast trigger that records it separately.
    #[must_use]
    pub const fn without_replicate(self) -> CastingKinds {
        CastingKinds([self.0[0] & !Self::REPLICATE, self.0[1]])
    }

    /// The kinds other than the alternative cost of the first byte, as blitz is.
    #[must_use]
    pub const fn without_alternative(self) -> CastingKinds {
        CastingKinds([self.0[0] & Self::ADDITIONAL_MASK, self.0[1]])
    }

    /// The compact value used to store these kinds with a cast trigger: the first byte only.
    /// A cast trigger that asks about a kind of the second byte reads the spell's casting
    /// options while the spell is on the stack.
    pub const fn packed(self) -> u8 {
        self.0[0]
    }

    /// Restores a value produced by [`CastingKinds::packed`].
    pub const fn from_packed(packed: u8) -> CastingKinds {
        let kinds = CastingKinds([packed, 0]);
        assert!(kinds.alternative() <= LARGEST_CODE);
        kinds
    }

    const fn alternative(self) -> u8 {
        (self.0[0] & !Self::ADDITIONAL_MASK) >> Self::ALTERNATIVE_SHIFT
    }

    /// The code of the alternative cost kept in the second byte `high`, 0 for none.
    const fn extra_alternative(high: u8) -> u8 {
        (high & Self::EXTRA_ALTERNATIVE_MASK) >> Self::EXTRA_ALTERNATIVE_SHIFT
    }

    /// The code of the additional cost kept in the last bits of the second byte `high`, 0 for none.
    const fn one_of(high: u8) -> u8 {
        high >> Self::ONE_OF_SHIFT
    }

    /// Whether `kind` is one of those that share a code, so that a face may have only one of them.
    pub(crate) const fn shares_code(kind: CastingKind) -> bool {
        matches!(encoding(kind), Encoding::OneOf(_))
    }

    /// A bit for each kind at its place in the list ([`CastingKind::index`]), as a memo store
    /// indexes it.
    #[inline]
    pub const fn bits(self) -> u64 {
        let [low, high] = self.0;
        let mut bits = (low & 0b111) as u64;
        if low & Self::REPLICATE != 0 {
            bits |= 1 << CastingKind::Replicate.index();
        }
        if let Some(kind) = BY_CODE[self.alternative() as usize] {
            bits |= 1 << kind.index();
        }
        if high != 0 {
            bits |= Self::extra_bits(high);
        }
        bits
    }

    /// The bits of [`CastingKinds::bits`] of the kinds in the second byte.
    #[cold]
    const fn extra_bits(high: u8) -> u64 {
        let mut bits = 0;
        let mut i = 0;
        while i < CastingKind::ALL.len() {
            let kind = CastingKind::ALL[i];
            let paid = match encoding(kind) {
                Encoding::Extra(bit) => high & (1 << bit) != 0,
                Encoding::ExtraAlternative(code) => Self::extra_alternative(high) == code,
                Encoding::OneOf(code) => Self::one_of(high) == code,
                Encoding::Additional(_) | Encoding::Alternative(_) => false,
            };
            if paid {
                bits |= 1 << kind.index();
            }
            i += 1;
        }
        bits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALTERNATIVES: [CastingKind; 14] = [
        CastingKind::Impending,
        CastingKind::Overload,
        CastingKind::Evoke,
        CastingKind::Alternative,
        CastingKind::Escape,
        CastingKind::Mutate,
        CastingKind::Dash,
        CastingKind::Warp,
        CastingKind::Miracle,
        CastingKind::Flashback,
        CastingKind::Madness,
        CastingKind::Blitz,
        CastingKind::Foretell,
        CastingKind::Mayhem,
    ];

    /// The additional costs of the second byte, which a spell may have beside the first byte's.
    const LATER_ADDITIONAL: [CastingKind; 2] = [CastingKind::Bargain, CastingKind::Gift];

    /// The additional costs of the second byte of which a spell has at most one, and the value of
    /// that byte for each alone.
    const ONE_OF: [(CastingKind, u8); 3] = [
        (CastingKind::Evidence, 1 << 6),
        (CastingKind::Additional, 1 << 7),
        (CastingKind::Teamwork, 0b11 << 6),
    ];

    /// The alternative costs of the second byte, of which a spell has at most one, and the value
    /// of that byte for each alone.
    const LATER_ALTERNATIVES: [(CastingKind, u8); 10] = [
        (CastingKind::Spectacle, 1 << 2),
        (CastingKind::Surge, 1 << 3),
        (CastingKind::Freerunning, 0b11 << 2),
        (CastingKind::WebSlinging, 1 << 4),
        (CastingKind::Sneak, 1 << 5),
        (CastingKind::Awaken, 5 << 2),
        (CastingKind::FromGraveyard, 6 << 2),
        (CastingKind::Prowl, 7 << 2),
        (CastingKind::MoreThanMeetsTheEye, 9 << 2),
        (CastingKind::Emerge, 10 << 2),
    ];

    #[test]
    fn casting_kinds_packs_all_additional_and_alternative_kinds_in_two_bytes() {
        assert_eq!(size_of::<CastingKinds>(), 2);
        for &alt in &ALTERNATIVES {
            let first = CastingKinds::NONE
                .with(CastingKind::Kicker)
                .with(CastingKind::SecondKicker)
                .with(CastingKind::Offspring)
                .with(alt);
            let roundtrip = CastingKinds::from_packed(first.packed());
            assert_eq!(roundtrip, first);
            let kinds = LATER_ADDITIONAL
                .into_iter()
                .fold(first.with(CastingKind::Replicate), CastingKinds::with)
                .with(CastingKind::Teamwork);
            for kind in CastingKind::ALL {
                let alternative = ALTERNATIVES.contains(&kind)
                    || LATER_ALTERNATIVES.iter().any(|&(later, _)| later == kind)
                    || matches!(kind, CastingKind::Evidence | CastingKind::Additional);
                assert_eq!(
                    kinds.contains(kind),
                    !alternative || kind == alt,
                    "{kind:?}"
                );
                assert_eq!(roundtrip.contains(kind), kind == alt || kind.index() < 3);
            }
            let bits = kinds.bits();
            assert_eq!(bits & 0b111, 0b111);
            assert_eq!(bits & (1 << alt.index()), 1 << alt.index());
            // Three additional kinds, replicate, the alternative and the second byte's three.
            assert_eq!(bits.count_ones(), 8);
            assert_eq!(kinds.without_replicate().packed(), first.packed());
        }
    }

    /// Each alternative cost of the second byte is told from the others, though the code of
    /// freerunning has the bits of both spectacle and surge, and the additional costs beside it
    /// stay. The bytes are those that saved states hold.
    #[test]
    fn an_alternative_kind_of_the_second_byte_is_one_code() {
        let beside = LATER_ADDITIONAL
            .into_iter()
            .fold(CastingKinds::NONE, CastingKinds::with);
        for (paid, byte) in LATER_ALTERNATIVES {
            assert_eq!(CastingKinds::NONE.with(paid).0, [0, byte], "{paid:?}");
            for kinds in [beside.with(paid), beside.with(paid).with(paid)] {
                for kind in CastingKind::ALL {
                    assert_eq!(
                        kinds.contains(kind),
                        kind == paid || LATER_ADDITIONAL.contains(&kind),
                        "{kind:?} of {paid:?}"
                    );
                    assert_eq!(
                        kinds.bits() & (1 << kind.index()) != 0,
                        kinds.contains(kind),
                        "{kind:?} of {paid:?}"
                    );
                }
            }
        }
    }

    /// Each additional cost that shares a code is told from the other two, beside every kind that
    /// a spell may also have, though teamwork's code has the bits of both others.
    #[test]
    fn the_additional_costs_that_share_a_code_are_told_apart() {
        for (paid, byte) in ONE_OF {
            assert_eq!(CastingKinds::NONE.with(paid).0, [0, byte], "{paid:?}");
            for (beside, _) in LATER_ALTERNATIVES {
                let kinds = (LATER_ADDITIONAL.into_iter())
                    .fold(CastingKinds::NONE.with(beside), CastingKinds::with)
                    .with(paid)
                    .with(paid);
                for kind in CastingKind::ALL {
                    let expected =
                        kind == paid || kind == beside || LATER_ADDITIONAL.contains(&kind);
                    assert_eq!(kinds.contains(kind), expected, "{kind:?} of {paid:?}");
                    let bit = kinds.bits() & (1 << kind.index()) != 0;
                    assert_eq!(bit, expected, "{kind:?} of {paid:?}");
                }
            }
        }
    }

    /// Codes 1 to 10 and the additional bits of the first byte keep the values the one-byte
    /// store gave them, which saved states and cast triggers hold.
    #[test]
    fn the_first_byte_keeps_its_old_encoding() {
        assert_eq!(CastingKinds::NONE.with(CastingKind::Kicker).packed(), 1);
        assert_eq!(CastingKinds::NONE.with(CastingKind::Offspring).packed(), 4);
        assert_eq!(
            CastingKinds::NONE.with(CastingKind::Replicate).packed(),
            128
        );
        assert_eq!(
            CastingKinds::NONE.with(CastingKind::Impending).packed(),
            1 << 3
        );
        assert_eq!(
            CastingKinds::NONE.with(CastingKind::Flashback).packed(),
            10 << 3
        );
        assert_eq!(
            CastingKinds::NONE.with(CastingKind::Foretell).packed(),
            13 << 3
        );
        let later = LATER_ALTERNATIVES.into_iter().chain(ONE_OF);
        let later = later.map(|(kind, _)| kind);
        for kind in LATER_ADDITIONAL.into_iter().chain(later) {
            assert_eq!(CastingKinds::NONE.with(kind).packed(), 0, "{kind:?}");
        }
    }

    /// The hash of kinds without a kind of the second byte is the hash of the old one-byte store.
    #[test]
    fn kinds_without_a_second_byte_hash_as_one_byte() {
        use std::collections::hash_map::DefaultHasher;
        let hash = |value: &dyn Fn(&mut DefaultHasher)| {
            let mut h = DefaultHasher::new();
            value(&mut h);
            h.finish()
        };
        let kicked = CastingKinds::NONE
            .with(CastingKind::Kicker)
            .with(CastingKind::Dash);
        assert_eq!(
            hash(&|h| kicked.hash(h)),
            hash(&|h| kicked.packed().hash(h))
        );
        let gift = kicked.with(CastingKind::Gift);
        assert_ne!(hash(&|h| gift.hash(h)), hash(&|h| kicked.hash(h)));
    }
}
