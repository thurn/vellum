//! Enums whose variants are the bits of a fixed-width mask, such as the kinds of event a card
//! listens to. Cards add kinds over time, and a mask with too few bits would not fail where it
//! is declared: `1 << kind` panics in a debug build only when that kind is first used, and in a
//! release build the shift wraps, so the new kind silently shares an older kind's bit. The
//! `ZoneSet` byte overflowed this way when the command zone became its ninth zone.

/// Declares an enum whose variants are bits of a mask of type `$bits`, and its `bit` function,
/// and fails to compile once the enum has more variants than `$bits` has bits. A `const fn`
/// cannot count an enum's variants, so the macro counts them as it writes the enum. Variants
/// take no explicit discriminants: a variant's bit is its position.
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
            $($(#[$variant_meta:meta])* $variant:ident),* $(,)?
        }
        $(#[$bit_meta:meta])*
        $bit_vis:vis const fn bit(self) -> $bits:ty;
    ) => {
        $(#[$enum_meta])*
        $vis enum $kind {
            $($(#[$variant_meta])* $variant),*
        }

        impl $kind {
            $(#[$bit_meta])*
            #[inline]
            $bit_vis const fn bit(self) -> $bits {
                1 << self as u32
            }
        }

        const _: () = assert!(
            [$($kind::$variant),*].len() <= <$bits>::BITS as usize,
            concat!(
                stringify!($kind),
                " has more variants than its mask, ",
                stringify!($bits),
                ", has bits: widen the mask",
            ),
        );
    };
}
