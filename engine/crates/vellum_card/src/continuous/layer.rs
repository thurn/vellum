//! The order continuous effects apply in.

/// The layers and sublayers continuous effects apply in, in order
/// ([CR 613.1](https://yawgatog.com/resources/magic-rules/#R6131),
/// [CR 613.4](https://yawgatog.com/resources/magic-rules/#R6134)). Layer 1, copy effects, is
/// applied by choosing the copiable values before any of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    Control,
    /// Layer 4 starts with characteristic-defining abilities too (see CR 613.3).
    TypeDefining,
    Type,
    /// Layer 5 starts with characteristic-defining abilities (see CR 613.3).
    ColorDefining,
    Color,
    Ability,
    /// 7a: characteristic-defining abilities that define power and toughness.
    PtDefining,
    /// 7b: effects that set power and toughness to a number or value.
    PtSetting,
    /// 7c: effects and counters that modify power and toughness.
    PtModifying,
    /// 7d: effects that switch power and toughness.
    PtSwitching,
}
