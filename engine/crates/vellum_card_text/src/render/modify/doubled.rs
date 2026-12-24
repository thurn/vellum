//! The words of doubling and tripling a power or toughness.

use crate::continuous::{Modification, PtSigns};
use crate::effect::{Amount, Objects};
use crate::render::words::possessive;

/// "Double target creature's power and toughness" or "triple the power of target creature"
/// ([`Modification::MultiplyPt`]), of the power, the toughness or both. A longer name follows
/// them: "double the power and toughness of target creature you control".
pub(super) fn multiplied(factor: u8, (power, toughness): (bool, bool), who: &str) -> String {
    let times = if factor == 2 { "double" } else { "triple" };
    match (power, toughness) {
        (true, true) if who.split(' ').count() > 2 => {
            format!("{times} the power and toughness of {who}")
        }
        (true, true) => format!("{times} {} power and toughness", possessive(who)),
        // "Double target creature's power".
        (true, false) if who.split(' ').count() <= 2 => {
            format!("{times} {} power", possessive(who))
        }
        (true, false) => format!("{times} the power of {who}"),
        (false, _) => format!("{times} the toughness of {who}"),
    }
}

/// "Double the power of target creature you control": a bonus equal to its own power, and a
/// second change that lowers a negative power by as much as it is below 0 (CR 701.10b,
/// CR 701.10c). An amount is never negative (CR 107.1b), so only one of the two does anything.
pub(super) fn doubles_power(objects: Objects, modifications: &[Modification]) -> bool {
    matches!(
        modifications,
        [
            Modification::ModifyPtBy {
                power,
                toughness: Amount::Fixed(0),
                signs: PtSigns::Plus,
            },
            Modification::ModifyPtBy {
                power: Amount::Difference(Amount::Fixed(0), below),
                toughness: Amount::Fixed(0),
                signs: PtSigns::Minus,
            },
        ] if **power == Amount::Power(objects) && **below == Amount::Power(objects)
    )
}
