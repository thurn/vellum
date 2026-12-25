// Generated from the card store by `just card header`: notes go below the end marker.
//! Eddie Brock {2}{B}
//! Legendary Creature — Human Hero Villain, 3/3
//!
//! When Eddie Brock enters, return target creature card with mana value 1 or less from your
//! graveyard to the battlefield.
//! {3}{B}{R}{G}: Transform Eddie Brock. Activate only as a sorcery.
//!
//! Venom, Lethal Protector {3}{B}{R}{G}
//! Legendary Creature — Symbiote Hero Villain, 5/5
//!
//! Menace, trample, haste
//! Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then you
//! may put a permanent card with mana value X or less from your hand onto the battlefield, where X
//! is the sacrificed creature's mana value.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "X or less", where X is the mana value of the creature that Venom's ability sacrificed.
static PERMANENT_CARD_IN_HAND: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::ManaValue(Objects::Sacrificed)),
    ),
]);

pub static CARD: CardDef = card_with_shape(
    Card::EddieBrock,
    PrintedShape::EddieBrock,
    &[
        Printed::EddieBrock.abilities(&[
            when_enters(&return_to_battlefield(target())).target(&TargetSpec::graveyard_card(
                Filter::All(&[creature(), mana_value_at_most(1), yours()]),
            )),
            Ability::activated(Cost::mana(mana("{3}{B}{R}{G}")))
                .effect(&transform(this()))
                .as_a_sorcery(),
        ]),
        Printed::VenomLethalProtector
            .keywords(
                Keywords::MENACE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::HASTE),
            )
            .abilities(&[whenever_attacks(&sequence(&[
                may(you(), &sacrifice_another(you(), creature())),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        Effect::Draw {
                            player: you(),
                            count: Amount::ManaValue(Objects::Sacrificed),
                        },
                        may_choose_hidden(
                            you(),
                            cards_in(Zone::Hand, &Players::You, PERMANENT_CARD_IN_HAND),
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
                    ]),
                ),
            ]))]),
    ],
);
