// Generated from the card store by `just card header`: notes go below the end marker.
//! Visage of Dread {1}{B}
//! Artifact
//!
//! When this artifact enters, target opponent reveals their hand. You choose an artifact or
//! creature card from it. That player discards that card.
//! Craft with two creatures {5}{B} ({5}{B}, Exile this artifact, Exile the two from among creatures
//! you control and/or creature cards in your graveyard: Return this card transformed under its
//! owner's control. Craft only as a sorcery.)
//!
//! Dread Osseosaur
//! Creature — Dinosaur Skeleton Horror, 5/4
//!
//! Menace
//! Whenever this creature enters or attacks, you may mill two cards. (You may put the top two cards
//! of your library into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VisageOfDread,
    PrintedShape::VisageOfDread,
    &[
        Printed::VisageOfDread.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    reveal(hand_of(&target_player())),
                    choose(
                        you(),
                        cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::AnyOf(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Types(Types::CREATURE),
                            ]),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                ])),
            Ability::craft(Cost::of(
                mana("{5}{B}"),
                &CostPart::craft(Chosen::materials(creature(), Measure::Count(2))),
            )),
        ]),
        Printed::DreadOsseosaur
            .keywords(Keywords::MENACE)
            .abilities(&[
                Ability::triggered(&const { Trigger::ENTERS.also(&Trigger::ATTACKS) })
                    .effect(&may(you(), &mill(you(), 2))),
            ]),
    ],
);
