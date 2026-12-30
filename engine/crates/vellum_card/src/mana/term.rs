//! The constructors of a [`Term`], one part of the mana that an ability makes.

use super::{Kinds, ManaColor, ManaSet, Term};
use crate::characteristics::Colors;
use crate::effect::{Amount, Quality};
use crate::filter::Filter;

impl Term {
    /// `amount` mana of one kind, as "{U}{U}" in "Add {U}{U}." says.
    pub const fn of(color: ManaColor, amount: u8) -> Term {
        Term {
            kinds: Kinds::Fixed(1 << color.index()),
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// One mana of one kind, as "{W}" in "Add {W}{U}." says.
    pub const fn one(color: ManaColor) -> Term {
        Term::of(color, 1)
    }

    /// `amount` mana of one kind for each of what `amount` counts, as "Add {B} for each Swamp
    /// you control." says.
    pub const fn counted(color: ManaColor, amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(1 << color.index()),
            amount,
            uniform: false,
        }
    }

    /// `amount` units, each of any kind of `kinds` chosen apart, as "Add {W}{W}, {W}{U}, or
    /// {U}{U}." says of two units of {W} and {U}.
    pub const fn each_of(kinds: u8, amount: u8) -> Term {
        Term {
            kinds: Kinds::Fixed(kinds),
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// `amount` mana in any combination of colors, each unit's color chosen apart, as "Add X mana
    /// in any combination of colors." says with [`Amount::X`], the X of the ability's own cost
    /// (see [CR 107.3a]). Wizard's Rockets.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    pub const fn any_combination(amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(ManaSet::any_color(1).colors),
            amount,
            uniform: false,
        }
    }

    /// One mana of any type that a permanent matching `filter` could produce ([CR 106.7]).
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    pub const fn could_produce(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::CouldProduce(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of any color that a permanent matching `filter` could produce
    /// ([`Kinds::ColorsCouldProduce`]).
    pub const fn colors_could_produce(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::ColorsCouldProduce(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// `amount` mana of one type, chosen from those a permanent matching `filter` could produce
    /// (see [CR 106.7]), as where a card adds three mana of that type instead.
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    pub const fn could_produce_uniform(filter: &'static Filter, amount: Amount) -> Term {
        Term {
            kinds: Kinds::CouldProduce(filter),
            amount,
            uniform: true,
        }
    }

    /// One mana of any color among the cards in your graveyard that `filter` accepts
    /// ([`Kinds::ColorsOfMatchingInGraveyard`]).
    pub const fn colors_in_graveyard(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::ColorsOfMatchingInGraveyard(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of any color among the permanents `filter` accepts ([`Kinds::ColorsAmong`]).
    pub const fn colors_among(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::ColorsAmong(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of any of the colors of the cards exiled with this permanent.
    pub const fn colors_of_exiled_with_this() -> Term {
        Term {
            kinds: Kinds::ColorsOfExiledWithThis,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "Add one mana of any of this creature's colors." ([`Kinds::ColorsOfThis`]), as Tazri,
    /// Stalwart Survivor gives each creature its controller has.
    pub const fn colors_of_this() -> Term {
        Term {
            kinds: Kinds::ColorsOfThis,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of `color` if a card exiled with this permanent has it
    /// ([`Kinds::IfExiledWithThis`]).
    const fn if_exiled(color: ManaColor) -> Term {
        Term {
            kinds: Kinds::IfExiledWithThis(color),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "For each color among the exiled cards used to craft this creature, add one mana of that
    /// color.", as Sunbird Effigy says: the product of its [`crate::Ability::mana_of`].
    pub const EACH_EXILED_COLOR: [Term; 5] = [
        Term::if_exiled(ManaColor::White),
        Term::if_exiled(ManaColor::Blue),
        Term::if_exiled(ManaColor::Black),
        Term::if_exiled(ManaColor::Red),
        Term::if_exiled(ManaColor::Green),
    ];

    /// One mana of `color` if you control a permanent of it ([`Kinds::IfControlsColor`]).
    const fn if_controls(color: ManaColor) -> Term {
        Term {
            kinds: Kinds::IfControlsColor(color),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "For each color among permanents you control, add one mana of that color.", as
    /// Faeburrow Elder says: the product of its [`crate::Ability::mana_of`].
    pub const EACH_COLOR_AMONG_YOUR_PERMANENTS: [Term; 5] = [
        Term::if_controls(ManaColor::White),
        Term::if_controls(ManaColor::Blue),
        Term::if_controls(ManaColor::Black),
        Term::if_controls(ManaColor::Red),
        Term::if_controls(ManaColor::Green),
    ];

    /// "For each color among monocolored permanents you control, add one mana of that color.",
    /// as Tarnation Vista says: the product of its [`crate::Ability::mana_of`]. A monocolored
    /// permanent has one color, so each term asks for the colors among those of its color
    /// (CR 105.2a: "A monocolored object is exactly one of the five colors.").
    pub const EACH_MONOCOLORED_COLOR: [Term; 5] = {
        use crate::effect::build::{permanents, yours};
        macro_rules! among {
            ($mana:ident, $color:expr) => {
                Term::counted(
                    ManaColor::$mana,
                    Amount::Distinct(
                        Quality::Color,
                        &permanents(Filter::All(&[
                            Filter::Colors($color),
                            Filter::Not(&Filter::Multicolored),
                            yours(),
                        ])),
                    ),
                )
            };
        }
        [
            among!(White, Colors::WHITE),
            among!(Blue, Colors::BLUE),
            among!(Black, Colors::BLACK),
            among!(Red, Colors::RED),
            among!(Green, Colors::GREEN),
        ]
    };

    /// `amount` mana of colors in the commander's identity ([`Kinds::CommanderIdentity`]).
    pub const fn commander_identity(amount: u8) -> Term {
        Term {
            kinds: Kinds::CommanderIdentity,
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// One mana of the color the source permanent chose as it entered ([`Kinds::Chosen`]).
    pub const fn chosen_color() -> Term {
        Term {
            kinds: Kinds::Chosen,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "Choose a color. Add an amount of mana of that color equal to your devotion to that
    /// color." ([`Kinds::DevotionColor`], see [CR 700.5]).
    ///
    /// [CR 700.5]: https://yawgatog.com/resources/magic-rules/#R7005
    pub const fn devotion_to_chosen() -> Term {
        Term {
            kinds: Kinds::DevotionColor,
            amount: Amount::Devotion {
                players: crate::Players::You,
                colors: Colors::ALL,
            },
            uniform: true,
        }
    }

    /// The term of a [`ManaSet`]: `amount` mana of one kind of its colors.
    pub const fn of_set(set: ManaSet) -> Term {
        Term {
            kinds: Kinds::Fixed(set.colors),
            amount: Amount::Fixed(set.amount),
            uniform: set.colors.count_ones() > 1,
        }
    }

    /// The [`ManaSet`] that says the same as this term, if one does: a fixed amount, of one
    /// kind, of units of one kind together ([`Term::uniform`]), or a single unit.
    pub const fn as_set(self) -> Option<ManaSet> {
        let (Kinds::Fixed(colors), Amount::Fixed(amount)) = (self.kinds, self.amount) else {
            return None;
        };
        if colors.is_power_of_two() || self.uniform || amount == 1 {
            Some(ManaSet { colors, amount })
        } else {
            None
        }
    }
}
