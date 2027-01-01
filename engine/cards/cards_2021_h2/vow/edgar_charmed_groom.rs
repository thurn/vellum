// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, Charmed Groom {2}{W}{B}
//! Legendary Creature — Vampire Noble, 4/4
//!
//! Other Vampires you control get +1/+1.
//! When Edgar dies, return it to the battlefield transformed under its owner's control.
//!
//! Edgar Markov's Coffin
//! Legendary Artifact
//!
//! At the beginning of your upkeep, create a 1/1 white and black Vampire creature token with
//! lifelink and put a bloodline counter on Edgar Markov's Coffin. Then if there are three or more
//! bloodline counters on it, remove those counters and transform it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VAMPIRE: CardDef = Token::VampireTokenWb.keywords(Keywords::LIFELINK).card();
const BLOODLINES: Amount = Amount::Counters(Objects::This, CounterKind::Bloodline);

pub static CARD: CardDef = card_with_shape(
    Card::EdgarCharmedGroom,
    PrintedShape::EdgarCharmedGroom,
    &[
        Printed::EdgarCharmedGroom.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    yours(),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::DIES)
                .effect(&return_transformed(Objects::TriggeredOnIn(Zone::Graveyard))),
        ]),
        Printed::EdgarMarkovsCoffin.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            create_tokens(you(), &VAMPIRE, 1),
            add_counters(this(), CounterKind::Bloodline, 1),
            if_then(
                Condition::Compare(BLOODLINES, Comparison::AtLeast, Amount::Fixed(3)),
                &sequence(&[
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: this(),
                        kind: Some(CounterKind::Bloodline),
                        count: BLOODLINES,
                        up_to: false,
                    }),
                    transform(this()),
                ]),
            ),
        ]))]),
    ],
)
.creating(&[&VAMPIRE]);
