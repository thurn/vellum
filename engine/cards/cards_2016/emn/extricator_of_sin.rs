// Generated from the card store by `just card header`: notes go below the end marker.
//! Extricator of Sin {2}{W}
//! Creature — Human Cleric, 0/3
//!
//! When this creature enters, you may sacrifice another permanent. If you do, create a 3/2
//! colorless Eldrazi Horror creature token.
//! Delirium — At the beginning of your upkeep, if there are four or more card types among cards in
//! your graveyard, transform this creature.
//!
//! Extricator of Flesh
//! Creature — Eldrazi Horror, 3/5
//!
//! Eldrazi you control have vigilance.
//! {2}, {T}, Sacrifice a non-Eldrazi creature: Create a 3/2 colorless Eldrazi Horror creature
//! token.
// End of the generated card header.
// Provisional (unread 43b66494d5fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Extricator of Sin // Extricator of Flesh
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::ExtricatorOfSin,
    PrintedShape::ExtricatorOfSin,
    &[
        Printed::ExtricatorOfSin
            .abilities(&[
                when_enters(&sequence(&[
                    may(you(), &sacrifice_another(you(), Filter::Any)),
                    if_then(Condition::Did, &create_tokens(you(), &ELDRAZI_HORROR, 1)),
                ])),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ))
                    .effect(&transform(this())),
            ])
            .flavor_words(&[FlavorWord::new(1, "Delirium")]),
        Printed::ExtricatorOfFlesh.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Eldrazi),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
            }),
            Ability::activated(Cost::of(
                mana("{2}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Eldrazi)),
                    ])),
                ],
            ))
            .effect(&create_tokens(you(), &ELDRAZI_HORROR, 1)),
        ]),
    ],
)
.creating(&[&ELDRAZI_HORROR]);
