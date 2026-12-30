//! The expansion a card's name was first printed in
//! ([`crate::Filter::NameFirstPrintedIn`]).

/// The names originally printed in one expansion. A set crate's build script generates one for
/// each expansion its card files name, as `FirstPrinted::Hml`, from the card store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SetCode {
    /// The set's code, lowercase, as "hml".
    pub code: &'static str,
    /// The set's name as printed, as "Homelands".
    pub name: &'static str,
    /// The name of each face of each card first printed in the set, sorted, each once, and no
    /// token's.
    pub names: &'static [&'static str],
}
