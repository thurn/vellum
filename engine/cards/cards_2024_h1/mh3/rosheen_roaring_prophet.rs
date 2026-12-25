// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosheen, Roaring Prophet {2}{R}{G}
//! Legendary Creature — Giant Shaman, 4/4
//!
//! When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among
//! them into your hand.
//! {T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each
//! card revealed this way. Spend this mana only on costs that contain {X}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among
/// them into your hand." The card is chosen from those the mill moved.
static MILL_THEN_TAKE_X: Effect = sequence(&[
    mill(you(), 6),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::ManaCostHasX),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
]);

/// "Spend this mana only on costs that contain {X}."
static COSTS_WITH_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::CostsWithX,
    rider: None,
};

pub static CARD: CardDef = Printed::RosheenRoaringProphet
    .abilities(&[
        when_enters(&MILL_THEN_TAKE_X),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::reveal_any_number(Filter::ManaCostHasX),
            ]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Reveal))),
            )],
        )
        .spent_only(&COSTS_WITH_X),
    ])
    .card();
