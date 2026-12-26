// Generated from the card store by `just card header`: notes go below the end marker.
//! Howlpack Piper {3}{G}
//! Creature — Human Werewolf, 2/2
//!
//! This spell can't be countered.
//! {1}{G}, {T}: You may put a creature card from your hand onto the battlefield. If it's a Wolf or
//! Werewolf, untap this creature. Activate only as a sorcery.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Wildsong Howler
//! Creature — Werewolf, 4/4
//!
//! Whenever this creature enters or transforms into Wildsong Howler, look at the top six cards of
//! your library. You may reveal a creature card from among them and put it into your hand. Put the
//! rest on the bottom of your library in a random order.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PIPE: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
    if_then(
        Condition::Is(
            those(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
        ),
        &Effect::Untap(this()),
    ),
]);

pub static CARD: CardDef = card_with_shape(
    Card::HowlpackPiper,
    PrintedShape::HowlpackPiper,
    &[
        Printed::HowlpackPiper.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::Counter(Objects::This),
                when: When::Never,
            }),
            Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
                .effect(&PIPE)
                .as_a_sorcery(),
            Ability::daybound(),
        ]),
        Printed::WildsongHowler.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::EntersOrTransformsInto,
                vellum_card::Subject::This,
            ))
            .effect(&dig(
                you(),
                6,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
                LibraryOrder::Random,
            )),
            Ability::nightbound(),
        ]),
    ],
);
