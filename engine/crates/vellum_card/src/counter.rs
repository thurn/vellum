//! The kinds of counter: one list, from which the vocabulary's type and every table of
//! their names is written.

// The list, `counter_kinds!`, one entry for each kind the pool's Oracle text names
// (`data/catalogs.json`), written by the build script. The kinds the rules themselves read
// keep the names the hand-written list gave them: `PlusOne = "+1/+1"` and `MinusOne = "-1/-1"`
// ([CR 122.1a](https://yawgatog.com/resources/magic-rules/#R1221a): "A +X/+Y counter on a
// creature or on a creature card in a zone other than the battlefield, where X and Y are
// numbers, adds X to that object's power and Y to that object's toughness."), and `Loyalty`
// ([CR 122.1e](https://yawgatog.com/resources/magic-rules/#R1221e): "The number of loyalty
// counters on a planeswalker on the battlefield indicates how much loyalty it has."). A new
// kind is a new entry of the catalogs' list and nothing else: [`CounterKind`], its names and
// every table another crate keeps by kind are written from it.
include!(concat!(env!("OUT_DIR"), "/counter_kinds.rs"));

/// Writes [`CounterKind`] from the list.
macro_rules! vocabulary {
    ($($(#[$doc:meta])* $variant:ident = $name:literal),* $(,)?) => {
        /// A kind of counter
        /// ([CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)): "Counters with
        /// the same name or description are interchangeable." The kinds are the entries of
        /// [`counter_kinds`], in its order. For example, Seasoned Cryomancer and Impede
        /// Momentum use stun counters, and Wingshield Agent and Sanctuary Warden use shield
        /// counters. Venerated Rotpriest and Caress of Phyrexia give players poison counters.
        /// Living End and Rift Bolt use time counters, and Invasion of Zendikar and Invasion
        /// of Gobakhan use defense counters.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u16)]
        pub enum CounterKind {
            $($(#[$doc])* $variant),*
        }

        impl CounterKind {
            /// Every kind, in the order of the list.
            pub const ALL: &[CounterKind] = &[$(CounterKind::$variant),*];

            /// Its name in the rules, as in "a time counter" (CR 122.1).
            pub const fn name(self) -> &'static str {
                match self {
                    $(CounterKind::$variant => $name),*
                }
            }
        }
    };
}

counter_kinds!(vocabulary);

// The catalog stays alphabetical for lookups and oracle exports. A position hash numbers the
// kinds as they were before ember and the "hexproof from" kinds joined, then ember, then
// those, then "+0/+2" and "+2/+0", so adding them changed no hash of a game with energy, ice or
// stun counters. A number
// below 255 is one byte of the hash, and a later one is the byte 255 and then two bytes of its
// own, so no kind's bytes begin another's.
impl std::hash::Hash for CounterKind {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // The place a kind had before the two kinds numbered last joined.
        const fn place(kind: CounterKind) -> u16 {
            let index = kind as u16;
            index
                - (index > CounterKind::PlusZeroPlusTwo as u16) as u16
                - (index > CounterKind::PlusTwoPlusZero as u16) as u16
        }
        const FIRST: u16 = place(CounterKind::HexproofFromActivatedAndTriggeredAbilities);
        const LAST: u16 = place(CounterKind::HexproofFromWhite);
        const HEXPROOF_FROM: u16 = LAST - FIRST + 1;
        // Ember's number: the last of the kinds that are not "hexproof from".
        #[allow(
            clippy::cast_possible_truncation,
            reason = "`repr(u16)` numbers every kind, so the last place fits"
        )]
        const KINDS: u16 = (CounterKind::ALL.len() - 2) as u16;
        const EMBER: u16 = KINDS - 1 - HEXPROOF_FROM;
        let index = place(*self);
        let number = if *self == Self::PlusZeroPlusTwo {
            KINDS
        } else if *self == Self::PlusTwoPlusZero {
            KINDS + 1
        } else if *self == Self::Ember {
            EMBER
        } else if (FIRST..=LAST).contains(&index) {
            EMBER + 1 + (index - FIRST)
        } else {
            let skipped = if index > LAST { HEXPROOF_FROM } else { 0 };
            index - skipped - u16::from(index > place(Self::Ember))
        };
        match u8::try_from(number) {
            Ok(byte) if byte != u8::MAX => state.write_u8(byte),
            _ => {
                state.write_u8(u8::MAX);
                state.write_u16(number);
            }
        }
    }
}

impl CounterKind {
    /// What one counter of this kind adds to power and toughness ([CR 122.1a]): "A +X/+Y
    /// counter on a creature or on a creature card in a zone other than the battlefield,
    /// where X and Y are numbers, adds X to that object's power and Y to that object's
    /// toughness." `None` for a kind that changes neither.
    ///
    /// [CR 122.1a]: https://yawgatog.com/resources/magic-rules/#R1221a
    pub const fn pt_change(self) -> Option<(i8, i8)> {
        const fn signed(sign: u8, digit: u8) -> Option<i8> {
            match sign {
                b'+' if digit.is_ascii_digit() => Some((digit - b'0').cast_signed()),
                b'-' if digit.is_ascii_digit() => Some(-((digit - b'0').cast_signed())),
                _ => None,
            }
        }
        match self.name().as_bytes() {
            &[a, x, b'/', b, y] => match (signed(a, x), signed(b, y)) {
                (Some(power), Some(toughness)) => Some((power, toughness)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The keyword a counter of this kind grants (see [CR 122.1b]). Only keywords the
    /// engine implements have a bit here.
    ///
    /// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "adding an ordinary counter to the generated catalog grants no keyword"
    )]
    pub const fn keywords(self) -> crate::Keywords {
        use crate::Keywords;
        match self {
            CounterKind::Deathtouch => Keywords::DEATHTOUCH,
            CounterKind::Decayed => Keywords::DECAYED,
            CounterKind::DoubleStrike => Keywords::DOUBLE_STRIKE,
            CounterKind::FirstStrike => Keywords::FIRST_STRIKE,
            CounterKind::Flying => Keywords::FLYING,
            CounterKind::Haste => Keywords::HASTE,
            CounterKind::Hexproof => Keywords::HEXPROOF,
            // Each is a hexproof ability of its own (see CR 702.11d).
            CounterKind::HexproofFromActivatedAndTriggeredAbilities => {
                Keywords::HEXPROOF_FROM_ABILITIES
            }
            CounterKind::HexproofFromBlack => Keywords::HEXPROOF_FROM_BLACK,
            CounterKind::HexproofFromBlue => Keywords::HEXPROOF_FROM_BLUE,
            CounterKind::HexproofFromGreen => Keywords::HEXPROOF_FROM_GREEN,
            CounterKind::HexproofFromInstants => Keywords::HEXPROOF_FROM_INSTANTS,
            CounterKind::HexproofFromMonocolored => Keywords::HEXPROOF_FROM_MONOCOLORED,
            CounterKind::HexproofFromMulticolored => Keywords::HEXPROOF_FROM_MULTICOLORED,
            CounterKind::HexproofFromPlaneswalkers => Keywords::HEXPROOF_FROM_PLANESWALKERS,
            CounterKind::HexproofFromRed => Keywords::HEXPROOF_FROM_RED,
            CounterKind::HexproofFromWhite => Keywords::HEXPROOF_FROM_WHITE,
            CounterKind::Indestructible => Keywords::INDESTRUCTIBLE,
            CounterKind::Lifelink => Keywords::LIFELINK,
            CounterKind::Menace => Keywords::MENACE,
            CounterKind::Reach => Keywords::REACH,
            CounterKind::Shadow => Keywords::SHADOW,
            CounterKind::Trample => Keywords::TRAMPLE,
            CounterKind::Vigilance => Keywords::VIGILANCE,
            _ => Keywords::NONE,
        }
    }

    /// Whether the keyword a counter of this kind grants is more than its bit in
    /// [`CounterKind::keywords`]: decayed is also a triggered ability ([CR 702.147a]):
    /// "“Decayed” means “This creature can’t block” and “When this creature attacks, sacrifice
    /// it at end of combat.”" Exalted has no bit and is only a triggered ability
    /// ([CR 702.83a]): "“Exalted” means “Whenever a creature you control attacks alone, that
    /// creature gets +1/+1 until end of turn.”" A card that puts such a counter on a permanent
    /// lists the ability, [`crate::Ability::decayed`] or [`crate::Ability::exalted`], in its
    /// face's [`crate::Face::grants`], and layer 6 grants it from there.
    ///
    /// [CR 702.147a]: https://yawgatog.com/resources/magic-rules/#R702147a
    /// [CR 702.83a]: https://yawgatog.com/resources/magic-rules/#R70283a
    pub const fn grants_ability(self) -> bool {
        matches!(self, CounterKind::Decayed | CounterKind::Exalted)
    }

    /// Whether `ability` is the one a counter of this kind grants
    /// ([`CounterKind::grants_ability`]).
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "adding an ordinary counter to the generated catalog grants no ability"
    )]
    pub fn is_ability(self, ability: &crate::Ability) -> bool {
        match self {
            CounterKind::Decayed => ability.is_decayed_trigger(),
            CounterKind::Exalted => ability.is_exalted(),
            _ => false,
        }
    }

    /// Whether a counter of this kind gives its object a keyword ([CR 122.1b]): "A keyword
    /// counter on a permanent or on a card in a zone other than the battlefield causes that
    /// object to gain that keyword." The keyword is a bit ([`CounterKind::keywords`]), an
    /// ability ([`CounterKind::grants_ability`]) or both.
    ///
    /// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
    pub const fn is_keyword(self) -> bool {
        !self.keywords().is_empty() || self.grants_ability()
    }

    /// The kind the rules call `name`.
    pub fn named(name: &str) -> Option<CounterKind> {
        CounterKind::ALL.iter().copied().find(|k| k.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{Hash, Hasher};

    use super::CounterKind;

    /// CR 122.1: a kind is its name, so no two entries of the list share one, and each
    /// kind is found again by its own.
    #[test]
    fn a_kind_is_found_by_its_name() {
        for &kind in CounterKind::ALL {
            assert_eq!(CounterKind::named(kind.name()), Some(kind));
            assert_eq!(CounterKind::ALL[kind as usize], kind);
        }
        assert_eq!(CounterKind::named("no such"), None);
    }

    /// CR 122.1: kinds of different names are different kinds, so each hashes bytes of its
    /// own, and no kind's bytes begin another's.
    #[test]
    fn no_two_kinds_hash_alike() {
        let hashed: Vec<Vec<u8>> = (CounterKind::ALL.iter())
            .map(|kind| {
                let mut bytes = Bytes(Vec::new());
                kind.hash(&mut bytes);
                bytes.0
            })
            .collect();
        for (i, a) in hashed.iter().enumerate() {
            for (j, b) in hashed.iter().enumerate() {
                assert!(i == j || !b.starts_with(a), "{:?}", CounterKind::ALL[j]);
            }
        }
    }

    struct Bytes(Vec<u8>);

    impl Hasher for Bytes {
        fn finish(&self) -> u64 {
            0
        }

        fn write(&mut self, bytes: &[u8]) {
            self.0.extend_from_slice(bytes);
        }
    }
}
