// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephiroth, Fabled SOLDIER {2}{B}
//! Legendary Creature — Human Avatar Soldier, 3/3
//!
//! Whenever Sephiroth enters or attacks, you may sacrifice another creature. If you do, draw a
//! card.
//! Whenever another creature dies, target opponent loses 1 life and you gain 1 life. If this is the
//! fourth time this ability has resolved this turn, transform Sephiroth.
//!
//! Sephiroth, One-Winged Angel
//! Legendary Creature — Angel Nightmare Avatar, 5/5
//!
//! Flying
//! Super Nova — As this creature transforms into Sephiroth, One-Winged Angel, you get an emblem
//! with "Whenever a creature dies, target opponent loses 1 life and you gain 1 life."
//! Whenever Sephiroth attacks, you may sacrifice any number of other creatures. If you do, draw
//! that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may sacrifice another creature. If you do, draw a card."
static SACRIFICE_AND_DRAW: Effect = sequence(&[
    may(you(), &sacrifice_another(you(), creature())),
    if_then(if_you_do(), &draw(you(), 1)),
]);

pub static CARD: CardDef = card_with_shape(
    Card::SephirothFabledSoldier,
    PrintedShape::SephirothFabledSoldier,
    &[
        Printed::SephirothFabledSoldier.abilities(&[
            when_enters(&SACRIFICE_AND_DRAW),
            whenever_attacks(&SACRIFICE_AND_DRAW).in_paragraph_before(),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Another(creature()),
            ))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::TimesResolvedThisTurn,
                        Comparison::Equal,
                        Amount::Fixed(4),
                    ),
                    &transform(this()),
                ),
            ])),
        ]),
        Printed::SephirothOneWingedAngel
            .keywords(Keywords::FLYING)
            .flavor_words(&[FlavorWord::new(0, "Super Nova")])
            .abilities(&[
                Ability::replacing(&Replacement::this_transforms(Rewrite::Also))
                    .effect(&get_emblem(you(), &EMBLEM)),
                whenever_attacks(&sequence(&[
                    choose_any_number(
                        you(),
                        Objects::Other(&permanents(Filter::All(&[
                            creature(),
                            Filter::Whose(&Players::You),
                        ]))),
                        Prompt::new(Purpose::Sacrifice),
                    ),
                    sacrifice(those()),
                    if_then(
                        if_you_do(),
                        &Effect::Draw {
                            player: you(),
                            count: Amount::ThatMany,
                        },
                    ),
                ])),
            ]),
    ],
)
.creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Sephiroth, One-Winged Angel Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::A(creature()),
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        lose_life(target_player(), 1),
        gain_life(you(), 1),
    ]))])],
);
