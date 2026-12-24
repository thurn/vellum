//! Checks of a die roll's results table.

use super::Malformed;

/// Whether a results table covers each result of a `sides`-sided die once, its rows in
/// order ([`Malformed::DieTable`]). An empty table reads the result later, so it passes.
pub(super) const fn die_table(sides: u8, results: &[crate::DieResult]) -> Result<(), Malformed> {
    if sides == 0 {
        return Err(Malformed::DieTable);
    }
    if results.is_empty() {
        return Ok(());
    }
    let mut next = 1;
    let mut i = 0;
    while i < results.len() {
        let row = results[i];
        if row.low != next || row.high < row.low || (row.high > sides && row.high != u8::MAX) {
            return Err(Malformed::DieTable);
        }
        // Nothing follows a row with no upper end.
        if row.high == u8::MAX && i + 1 < results.len() {
            return Err(Malformed::DieTable);
        }
        next = row.high.wrapping_add(1);
        i += 1;
    }
    if results[results.len() - 1].high >= sides {
        Ok(())
    } else {
        Err(Malformed::DieTable)
    }
}
