// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulrich of the Krallenhorde {3}{R}{G}
//! Legendary Creature — Human Werewolf, 4/4
//!
//! Whenever this creature enters or transforms into Ulrich of the Krallenhorde, target creature
//! gets +4/+4 until end of turn.
//! At the beginning of each upkeep, if no spells were cast last turn, transform Ulrich of the
//! Krallenhorde.
//!
//! Ulrich, Uncontested Alpha
//! Legendary Creature — Werewolf, 6/6
//!
//! Whenever this creature transforms into Ulrich, Uncontested Alpha, you may have it fight target
//! non-Werewolf creature you don't control.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform
//! Ulrich.
// End of the generated card header.
// Provisional (unread de451e7d89cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::ModifyPt(4, 4)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = card_with_shape(
    Card::UlrichOfTheKrallenhorde,
    PrintedShape::UlrichOfTheKrallenhorde,
    &[
        Printed::UlrichOfTheKrallenhorde
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::creature())
                    .effect(&JOINED_EFFECT_0),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .target(&TargetSpec::creature())
                .effect(&JOINED_EFFECT_0)
                .in_paragraph_before(),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ))
                    .effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
        Printed::UlrichUncontestedAlpha
            .abilities(&[
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Werewolf)),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ))
                .effect(&may(you(), &fight(this(), target()))),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Most(
                            Players::EachPlayer,
                            &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(2),
                    ))
                    .effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])]),
    ],
);
