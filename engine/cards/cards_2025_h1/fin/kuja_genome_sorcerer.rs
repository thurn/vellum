// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuja, Genome Sorcerer {2}{B}{R}
//! Legendary Creature — Human Mutant Wizard, 3/4
//!
//! At the beginning of your end step, create a tapped 0/1 black Wizard creature token with
//! "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent." Then if you
//! control four or more Wizards, transform Kuja.
//!
//! Trance Kuja, Fate Defied
//! Legendary Creature — Avatar Wizard, 4/6
//!
//! Flare Star — If a Wizard you control would deal damage to a permanent or player, it deals double
//! that damage instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WIZARDS_YOU_CONTROL: Filter = Filter::All(&[Filter::Subtype(Subtype::Wizard), yours()]);

static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&deal_damage_to(each_opponent(), 1)),
    ])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::KujaGenomeSorcerer,
    PrintedShape::KujaGenomeSorcerer,
    &[
        Printed::KujaGenomeSorcerer.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&sequence(&[
            create_tapped_tokens(you(), &WIZARD, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(WIZARDS_YOU_CONTROL)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &transform(this()),
            ),
        ]))]),
        Printed::TranceKujaFateDefied
            .abilities(&[Ability::replacing(&damage_times(
                &DamageMatch {
                    source: WIZARDS_YOU_CONTROL,
                    to: None,
                    combat: None,
                },
                2,
            ))])
            .flavor_words(&[FlavorWord::new(0, "Flare Star")]),
    ],
)
.creating(&[&WIZARD]);
