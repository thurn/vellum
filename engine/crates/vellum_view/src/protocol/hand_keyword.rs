//! The keyword of an ability used from the hand, by which the way chooser captions it.

/// The keyword of an ability used from the hand that the way chooser captions: channel, or one
/// of the special actions plot, foretell and suspend
/// ([CR 116.2](https://yawgatog.com/resources/magic-rules/#R1162): "There are twelve special
/// actions").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandKeyword {
    Channel,
    Plot,
    Foretell,
    Suspend,
}

impl HandKeyword {
    /// The keyword of `ability`, where the chooser captions it with one.
    pub(super) fn of(ability: &vellum_card::Ability) -> Option<HandKeyword> {
        if ability.is_channel() {
            Some(HandKeyword::Channel)
        } else if ability.is_plot() {
            Some(HandKeyword::Plot)
        } else if ability.is_foretell() {
            Some(HandKeyword::Foretell)
        } else if ability.suspend_time().is_some() {
            Some(HandKeyword::Suspend)
        } else {
            None
        }
    }

    /// Whether the ability is a special action rather than an ability that uses the stack.
    pub fn is_special_action(self) -> bool {
        self != HandKeyword::Channel
    }
}
