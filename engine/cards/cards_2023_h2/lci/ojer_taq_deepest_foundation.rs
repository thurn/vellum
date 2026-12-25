// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojer Taq, Deepest Foundation {4}{W}{W}
//! Legendary Creature — God, 6/6
//!
//! Vigilance
//! If one or more creature tokens would be created under your control, three times that many of
//! those tokens are created instead.
//! When Ojer Taq dies, return it to the battlefield tapped and transformed under its owner's
//! control.
//!
//! Temple of Civilization
//! Land
//!
//! (Transforms from Ojer Taq, Deepest Foundation.)
//! {T}: Add {W}.
//! {2}{W}, {T}: Transform this land. Activate only if you attacked with three or more creatures
//! this turn and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Only if you attacked with three or more creatures this turn": a creature that attacked twice
/// is one creature.
const THREE_ATTACKED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CreaturesAttacked, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = card_with_shape(
    Card::OjerTaqDeepestFoundation,
    PrintedShape::OjerTaqDeepestFoundation,
    &[
        Printed::OjerTaqDeepestFoundation
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::replacing(&Replacement::multiplies_tokens_of(
                    Types::CREATURE,
                    Players::You,
                    3,
                )),
                Ability::triggered(&Trigger::DIES)
                    .effect(&return_transformed_tapped(this_card_in_graveyard())),
            ]),
        Printed::TempleOfCivilization.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
                .only_if(&THREE_ATTACKED)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
);
