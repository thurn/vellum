//! Numbers too large for one [`Amount::Fixed`], written as a product: "1,000".

use crate::effect::Amount;

/// The number `amount` is, as Oracle text writes one of four digits or more ("1,000 life"), if it
/// is a fixed number times others: 10 times 100. `None` for a plain [`Amount::Fixed`] and for
/// any amount the game decides.
pub(in crate::render) fn fixed_product(amount: Amount) -> Option<String> {
    let Amount::Times(..) = amount else {
        return None;
    };
    Some(with_commas(product(amount)?))
}

fn product(amount: Amount) -> Option<u64> {
    if let Amount::Times(n, of) = amount {
        product(*of)?.checked_mul(n.into())
    } else if let Amount::Fixed(n) = amount {
        Some(n.into())
    } else {
        None
    }
}

/// `n` with a comma between each three digits: 1000 is "1,000".
fn with_commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_product_of_fixed_numbers_is_written_out() {
        static HUNDRED: Amount = Amount::Fixed(100);
        static THOUSAND: Amount = Amount::Times(10, &HUNDRED);
        static HUNDRED_THOUSAND: Amount = Amount::Times(100, &THOUSAND);
        static MILLION: Amount = Amount::Times(10, &HUNDRED_THOUSAND);
        let said = fixed_product;
        assert_eq!(said(Amount::Times(5, &HUNDRED)).as_deref(), Some("500"));
        assert_eq!(said(THOUSAND).as_deref(), Some("1,000"));
        assert_eq!(said(MILLION).as_deref(), Some("1,000,000"));
        assert_eq!(said(HUNDRED), None);
        assert_eq!(said(Amount::Times(10, &Amount::X)), None);
    }
}
