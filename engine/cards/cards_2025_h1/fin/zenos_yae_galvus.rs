// Generated from the card store by `just card header`: notes go below the end marker.
//! Zenos yae Galvus {3}{B}{B}
//! Legendary Creature — Human Noble Warrior, 4/4
//!
//! My First Friend — When Zenos yae Galvus enters, choose a creature an opponent controls. Until
//! end of turn, creatures other than Zenos yae Galvus and the chosen creature get -2/-2.
//! When the chosen creature leaves the battlefield, transform Zenos yae Galvus.
//!
//! Shinryu, Transcendent Rival
//! Legendary Creature — Dragon, 8/8
//!
//! Flying
//! As this creature transforms into Shinryu, choose an opponent.
//! Burning Chains — When the chosen player loses the game, you win the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures other than Zenos yae Galvus".
static OTHER_CREATURES: Objects = Objects::Other(&permanents(creature()));

pub static CARD: CardDef = card_with_shape(
    Card::ZenosYaeGalvus,
    PrintedShape::ZenosYaeGalvus,
    &[
        Printed::ZenosYaeGalvus
            .flavor_words(&[FlavorWord::new(0, "My First Friend")])
            .abilities(&[
                when_enters(&sequence(&[
                    choose(
                        you(),
                        permanents(Filter::All(&[
                            creature(),
                            Filter::Whose(&Players::EachOpponent),
                        ])),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    modify(
                        Objects::ExceptThose(&OTHER_CREATURES),
                        &[Modification::ModifyPt(-2, -2)],
                        Duration::EndOfTurn,
                    ),
                    // The one creature the instruction before left out is the chosen creature.
                    delay_with(1, Objects::ExceptThose(&OTHER_CREATURES)),
                ])),
                Ability::triggered(
                    &Trigger::of(
                        TriggerEvent::Leaves,
                        vellum_card::Subject::Carried(Filter::Any),
                    )
                    .next(),
                )
                .effect(&transform(this())),
            ]),
        Printed::ShinryuTranscendentRival
            .keywords(Keywords::FLYING)
            .flavor_words(&[FlavorWord::new(1, "Burning Chains")])
            .abilities(&[
                Ability::replacing(&Replacement::this_transforms(Rewrite::Choose(
                    ChosenKind::Opponent,
                    None,
                ))),
                Ability::triggered(&Trigger::player_loses(Players::Chosen))
                    .effect(&win_game(you())),
            ]),
    ],
);
