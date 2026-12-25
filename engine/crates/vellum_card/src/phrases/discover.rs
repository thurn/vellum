//! Discover, in the form that the first cards with it were written in.

/// "Discover X": [`crate::discover`](fn@crate::effect::build::discover) as a macro, which
/// Monstrous Vortex was written with before the vocabulary had [`crate::Effect::Discover`].
#[macro_export]
macro_rules! discover {
    ($x:expr) => {
        $crate::effect::build::discover($x)
    };
}
