//! Enums whose variants are the bits of a fixed-width mask, such as the kinds of event a card
//! listens to. Cards add kinds over time, and a mask with too few bits would not fail where it
//! is declared: `1 << kind` panics in a debug build only when that kind is first used, and in a
//! release build the shift wraps, so the new kind silently shares an older kind's bit. The
//! `ZoneSet` byte overflowed this way when the command zone became its ninth zone.

/// Declares an enum whose variants are bits of a mask of type `$bits`, and its `bit` function,
/// and fails to compile when a variant's number is not a bit of `$bits`. A `const fn` cannot
/// list an enum's variants, so the macro checks each one as it writes the enum.
///
/// A variant's bit is its number: its position, or the number written beside it
/// (`Played = 39,`). Write the numbers in an enum that many changes add to, so that a variant
/// put in the middle moves no other, and two variants given one number do not compile.
///
/// An enum whose mask is no single integer ends with `numbers below $limit;` in place of the
/// `bit` function, and writes its own.
///
/// Nine kinds in a byte do not compile:
///
/// ```compile_fail
/// vellum_card::bit_kinds! {
///     pub enum Nine {
///         A, B, C, D, E, F, G, H, I,
///     }
///     const fn bit(self) -> u8;
/// }
/// ```
#[macro_export]
macro_rules! bit_kinds {
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $kind:ident {
            $($(#[$variant_meta:meta])* $variant:ident $(= $number:literal)?),* $(,)?
        }
        $(#[$bit_meta:meta])*
        $bit_vis:vis const fn bit(self) -> $bits:ty;
    ) => {
        $crate::bit_kinds! {
            $(#[$enum_meta])*
            $vis enum $kind {
                $($(#[$variant_meta])* $variant $(= $number)?),*
            }
            numbers below <$bits>::BITS;
        }

        impl $kind {
            $(#[$bit_meta])*
            #[inline]
            $bit_vis const fn bit(self) -> $bits {
                1 << self as u32
            }
        }
    };
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $kind:ident {
            $($(#[$variant_meta:meta])* $variant:ident $(= $number:literal)?),* $(,)?
        }
        numbers below $limit:expr;
    ) => {
        $(#[$enum_meta])*
        $vis enum $kind {
            $($(#[$variant_meta])* $variant $(= $number)?),*
        }

        $($(#[$variant_meta])* const _: () = assert!(
            ($kind::$variant as u32) < $limit,
            concat!(
                stringify!($kind),
                "::",
                stringify!($variant),
                " has a number past the last bit of its mask: widen the mask",
            ),
        );)*
    };
}
