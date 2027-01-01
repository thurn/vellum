//! The table's list of unique face images, in face ID order.

use game_table::faces::{CARD_BACK, FaceList};
use vellum_card_records::{TokenMakers, card_records_among};
use vellum_protocol::testing::ViewBuilder;

#[test]
fn the_card_back_is_the_first_face_and_a_picture_is_listed_once() {
    let view = ViewBuilder::sample().build();
    let names = view
        .objects
        .iter()
        .filter_map(|object| object.name.as_deref());
    let records = card_records_among(names, TokenMakers::NONE);
    let list = FaceList::from_records(&records);
    assert_eq!(list.get(CARD_BACK).unwrap().image, records.card_back);
    let island = list.find("Island").expect("Island has a face");
    assert_ne!(island, CARD_BACK);
    let images: Vec<&str> = list.faces().iter().map(|f| f.image.as_str()).collect();
    let mut distinct = images.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(images.len(), distinct.len(), "each picture is listed once");
}

#[test]
fn an_object_with_a_printing_finds_that_printings_face_and_others_find_the_card() {
    let ixs: Vec<_> = vellum_card_records::PRINTINGS
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name == "Island")
        .map(|(i, _)| vellum_card_records::PrintingIx(i as u32))
        .collect();
    assert!(ixs.len() > 1, "the deck has several Island printings");
    let mut records = card_records_among(["Island"], TokenMakers::NONE);
    vellum_card_records::add_printings(&mut records, ixs.iter().copied());
    let list = FaceList::from_records(&records);
    let mut object = ViewBuilder::sample().build().objects[0].clone();
    object.name = Some("Island".to_owned());
    let ordinary = list.find_object(&object).expect("the card has a face");
    let mut shown = Vec::new();
    for &ix in &ixs {
        object.printing = Some(ix);
        let face = list.find_object(&object).expect("the printing has a face");
        assert_ne!(face, ordinary, "a printing is not the ordinary art");
        assert!(!shown.contains(&face), "each printing has its own face");
        shown.push(face);
    }
    object.printing = None;
    assert_eq!(list.find_object(&object), Some(ordinary));
    assert_eq!(
        list.find("Island"),
        Some(ordinary),
        "the name keeps its art"
    );
}

#[test]
fn a_token_uses_its_own_frame_while_its_printing_loads() {
    use game_table::faces::Faces;
    use kit_ui::input::FaceSize;
    use vellum_card_records::{record, token_printing_key};
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    let name = "Insect Token";
    let makers = [(name, "Overlord of the Mistmoors")];
    let makers = TokenMakers::new(&makers);
    let white = record(name, true, makers).unwrap();
    let green = record(name, true, TokenMakers::new(&[(name, "Scute Swarm")])).unwrap();
    assert_ne!(white.scryfall_id, green.scryfall_id);
    let key = token_printing_key(name, &green.scryfall_id);
    let records = card_records_among([name, &key], makers);
    let list = FaceList::from_records(&records);
    let ordinary = list.find(name).unwrap();
    let mut object = ObjectView::card(
        ObjectId(1),
        name,
        ZoneName::Battlefield,
        Side::YOU,
        Side::YOU,
    );
    object.token = true;
    object.token_printing = Some(key.into_boxed_str());
    let exact = list.find_object(&object).unwrap();
    assert_ne!(ordinary, exact);

    let mut faces = Faces::new(list);
    faces.arrived(ordinary, FaceSize::Board, 1);
    let (frame, layer) = faces.listed_board_of(&object, name);
    assert_eq!(frame.unwrap().colors, ["G"]);
    assert_eq!(layer, None);
    faces.arrived(exact, FaceSize::Board, 2);
    assert_eq!(faces.listed_board_of(&object, name).1, Some(2));
}

/// The inspector prints a permanent's size beside its printed one when they differ. No layout
/// check reads that line, and tokens that share a name differ in printed size.
#[test]
fn a_token_s_printed_size_is_its_own_printing_s_not_its_name_s() {
    use vellum_card_records::{record, token_printing_key};
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    let name = "Insect Token";
    let makers = [(name, "Overlord of the Mistmoors")];
    let makers = TokenMakers::new(&makers);
    let green = record(name, true, TokenMakers::new(&[(name, "Scute Swarm")])).unwrap();
    let key = token_printing_key(name, &green.scryfall_id);
    let list = FaceList::from_records(&card_records_among([name, &key], makers));
    let mut object = ObjectView::card(
        ObjectId(1),
        name,
        ZoneName::Battlefield,
        Side::YOU,
        Side::YOU,
    );
    object.token = true;
    assert_eq!(list.printed_stats(&object, name), Some([2, 1]));
    object.token_printing = Some(key.into_boxed_str());
    assert_eq!(list.printed_stats(&object, name), Some([1, 1]));
}

/// A layout check cannot distinguish two pictures in the same rectangle. The printing
/// key stays the same even after the token turns over.
#[test]
fn a_transforming_token_shows_the_same_face_on_the_board_and_in_preview() {
    use game_table::faces::Faces;
    use kit_ui::input::FaceSize;
    use vellum_card_records::{record, token_printing_key};
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    let name = "Incubator Token";
    let back = "Phyrexian Token";
    let entry = record(name, true, TokenMakers::NONE).unwrap();
    let key = token_printing_key(&entry.name, &entry.scryfall_id);
    let records = card_records_among([key.as_str()], TokenMakers::NONE);
    let list = FaceList::from_records(&records);
    let mut token = ObjectView::card(
        ObjectId(1),
        name,
        ZoneName::Battlefield,
        Side::YOU,
        Side::YOU,
    );
    token.token = true;
    token.token_printing = Some(key.into_boxed_str());
    token.other_face = Some(back.to_owned());
    let front = list.find_object(&token).unwrap();
    let reverse = list.find(back).unwrap();
    assert_ne!(front, reverse);
    assert_eq!(list.transforms_into(front), Some(reverse));

    let mut faces = Faces::new(list);
    faces.arrived(front, FaceSize::Board, 1);
    assert_eq!(faces.listed_board_of(&token, name).1, Some(1));
    token.name = Some(back.to_owned());
    token.other_face = Some(name.to_owned());
    token.transformed = true;
    assert_eq!(faces.list().find_object(&token), Some(reverse));
    assert_eq!(faces.listed_board_of(&token, back).1, None);
    faces.arrived(reverse, FaceSize::Board, 2);
    assert_eq!(faces.listed_board_of(&token, back).1, Some(2));
}

#[test]
fn flip_role_tokens_resolve_to_their_own_faces() {
    use vellum_card_records::{record, token_printing_key};
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    for name in [
        "Wicked",
        "Cursed",
        "Monster",
        "Sorcerer",
        "Virtuous",
        "Royal",
        "Young Hero",
    ] {
        let entry = record(name, true, TokenMakers::NONE).unwrap();
        let key = token_printing_key(name, &entry.scryfall_id);
        let records = card_records_among([name, &key], TokenMakers::NONE);
        let list = FaceList::from_records(&records);
        let mut object = ObjectView::card(
            ObjectId(1),
            name,
            ZoneName::Battlefield,
            Side::YOU,
            Side::YOU,
        );
        object.token = true;
        object.token_printing = Some(key.into_boxed_str());
        let face_id = list.find_object(&object).unwrap();
        let face = list.get(face_id).unwrap();
        assert_eq!(
            face.names.first().map(String::as_str),
            Some(name),
            "Role token {name} should show its own face, not the other half of a flip token"
        );
    }
}

#[test]
fn an_activated_ability_is_found_by_its_colon_outside_quotes_and_bare_reminder_text() {
    use game_table::faces::says_ability;
    let activated = |paragraph| says_ability(paragraph, false);
    assert!(activated("{T}: Add {U}."));
    assert!(activated(
        "Cycling {2} ({2}, Discard this card: Draw a card.)"
    ));
    assert!(!activated("({T}: Add {U}.)"));
    assert!(!activated(
        "Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this artifact: Add one mana of any color.\")"
    ));
    assert!(!activated("Flying"));
}

#[test]
fn a_triggered_ability_is_found_by_its_lead_word_or_reminder_text() {
    use game_table::faces::says_ability;
    let triggered = |paragraph| says_ability(paragraph, true);
    assert!(triggered("When this creature enters, draw a card."));
    assert!(triggered("At the beginning of your upkeep, scry 1."));
    assert!(triggered(
        "Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)"
    ));
    // An ability word, a flavor word or an anchor word may come first.
    assert!(triggered(
        "Vibro-Shock Gauntlets — When Shocker enters, he deals 2 damage to target creature and 2 damage to that creature's controller."
    ));
    assert!(triggered(
        "• Khans — At the beginning of your upkeep, exile the top card of your library."
    ));
    // The session sends a chapter's text itself, and a quoted trigger belongs to what gains it.
    assert!(!triggered(
        "III — When you next cast a creature spell this turn, it gains haste."
    ));
    assert!(!triggered(
        "This Saga gains \"Landfall — Whenever a land you control enters, draw a card.\""
    ));
    assert!(!triggered("Atop the library."));
    assert!(!triggered("Flying"));
    assert!(triggered("Prowess"));
    assert!(triggered("Flying, prowess"));
    assert!(!triggered("Other creatures you control have prowess."));
    // Ward is a triggered ability even where no reminder text says "whenever".
    assert!(triggered("Ward—Discard a card."));
    assert!(triggered("Flying, ward {2}"));
    assert!(!triggered("Equipped creature has ward {1}."));
    // A Case's reminder text says when it is solved with no "At".
    assert!(triggered(
        "To solve — You have no cards in hand. (If unsolved, solve at the beginning of your end step.)"
    ));
}

// The Mentor spec already shows this trigger on the second cast. The replay checks
// its motion but cannot tell a 1/1 token picture from the plate saying what triggered.
#[test]
fn a_monks_trigger_shows_prowess_instead_of_the_token_face() {
    let name = "Monk Token";
    let makers = [(name, "Monastery Mentor")];
    let records = card_records_among([name], TokenMakers::new(&makers));
    let list = FaceList::from_records(&records);
    let face = list
        .ability_face(name, None, true, 0, (None, None))
        .unwrap();
    let plate = list.get(face).unwrap().plate.as_ref().unwrap();
    assert_eq!(plate.rules, "Prowess");
}

#[test]
fn a_ward_without_reminder_text_keeps_its_own_plate_beside_another_trigger() {
    let name = "Sunset Saboteur";
    let list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let says = |nth| {
        let plate = list.plate(name, None, true, nth).expect("a trigger plate");
        list.get(plate)
            .unwrap()
            .plate
            .as_ref()
            .unwrap()
            .rules
            .clone()
    };
    assert_eq!(says(0), "Ward—Discard a card.");
    assert!(says(1).starts_with("Whenever this creature attacks"));
}

#[test]
fn an_ability_wears_the_picture_of_the_printing_its_source_object_shows() {
    use vellum_protocol::protocol::{Side, StackItem, ZoneName};
    let name = "Dandân";
    let ix = vellum_card_records::PRINTINGS
        .iter()
        .position(|p| p.name == name)
        .map(|i| vellum_card_records::PrintingIx(i as u32))
        .expect("the Dandân deck has a Dandân printing");
    let mut records = card_records_among([name], TokenMakers::NONE);
    vellum_card_records::add_printings(&mut records, [ix]);
    let list = FaceList::from_records(&records);
    let image = |face| list.get(face).unwrap().image.as_str();
    let printed = list.printing(ix).expect("the printing has a face");
    let ordinary = list.find(name).expect("the card has a face");
    let koi = list
        .plate(name, Some(ix), true, 0)
        .expect("the printing has the plate");
    let plain = list
        .plate(name, None, true, 0)
        .expect("the card has the plate");
    assert_eq!(
        image(koi),
        image(printed),
        "the plate covers the printing's art"
    );
    assert_eq!(
        image(plain),
        image(ordinary),
        "the default printing keeps its art"
    );
    assert_eq!(
        list.get(koi).unwrap().plate.as_ref().unwrap().rules,
        list.get(plain).unwrap().plate.as_ref().unwrap().rules,
        "both plates say the same ability"
    );

    // On the stack, each player's trigger takes the printing of its own source object.
    let mut builder = ViewBuilder::new();
    let mine = builder.card(ZoneName::Battlefield, Side::YOU, name).slot;
    let theirs = builder
        .card(ZoneName::Battlefield, Side::OPPONENT, name)
        .slot;
    let mut view = builder.build();
    for object in &mut view.objects {
        if object.slot == mine {
            object.printing = Some(ix);
        }
    }
    let trigger = |source, controller| StackItem::Ability {
        door: None,
        source: Some(source),
        ability: 1,
        granted: false,
        name: name.to_owned(),
        triggered: true,
        taps_to_pay: None,
        chapter: None,
        chapters: None,
        crew: None,
        station: false,
        speed: None,
        party: None,
        related_object: None,
        cycling: false,
        firebending: false,
        nth: 0,
        text: None,
        title: None,
        controller,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    };
    view.stack = vec![trigger(mine, Side::YOU), trigger(theirs, Side::OPPONENT)];
    assert_eq!(view.ability_printing(&view.stack[0]), Some(ix));
    assert_eq!(view.ability_printing(&view.stack[1]), None);
    let whole = list.read_whole(&view);
    assert!(
        whole.faces().contains(&koi),
        "my trigger is read as the koi"
    );
    assert!(
        whole.faces().contains(&plain),
        "theirs keeps the ordinary art"
    );
}
#[test]
fn back_face_sorting_before_front_face_keeps_its_own_image() {
    let records = card_records_among(
        ["Jace, Telepath Unbound", "Jace, Vryn's Prodigy"],
        TokenMakers::NONE,
    );
    let list = FaceList::from_records(&records);
    let front = list
        .find("Jace, Vryn's Prodigy")
        .expect("front face is listed");
    let back = list
        .find("Jace, Telepath Unbound")
        .expect("back face is listed");
    assert_ne!(front, back, "back face must not alias front face");
    assert_ne!(
        list.get(front).unwrap().image,
        list.get(back).unwrap().image,
        "back face keeps its own scan"
    );
}

#[test]
fn an_adventure_card_carries_both_faces_for_either_lookup_with_its_active_box() {
    use game_table::faces::AdventureBox;

    let records = card_records_among(
        ["Brazen Borrower", "Bonecrusher Giant", "Island"],
        TokenMakers::NONE,
    );
    let list = FaceList::from_records(&records);

    let borrower_id = list.find("Brazen Borrower").expect("permanent face listed");
    let theft_id = list.find("Petty Theft").expect("adventure face listed");
    assert_ne!(borrower_id, theft_id);
    assert_eq!(list.face_of("Brazen Borrower", 0), Some(borrower_id));
    assert_eq!(list.face_of("Brazen Borrower", 1), Some(theft_id));

    let borrower = list.get(borrower_id).unwrap();
    let theft = list.get(theft_id).unwrap();
    assert_eq!(borrower.image, theft.image);
    assert_eq!(borrower.names[0], "Brazen Borrower");
    assert_eq!(theft.names[0], "Brazen Borrower");
    assert_eq!(borrower.text, theft.text);
    assert_eq!(borrower.printed, Some([3, 1]));
    assert_eq!(theft.printed, None);
    assert_eq!(borrower.adventure_box(), Some(AdventureBox::Permanent));
    assert!(!borrower.is_adventure_active());
    assert_eq!(theft.adventure_box(), Some(AdventureBox::Adventure));
    assert!(theft.is_adventure_active());

    let borrower_adv = borrower
        .adventure
        .as_ref()
        .expect("permanent carries adventure");
    let theft_adv = theft
        .adventure
        .as_ref()
        .expect("adventure face carries adventure");
    assert_eq!(borrower_adv.name, "Petty Theft");
    assert_eq!(theft_adv.name, "Petty Theft");
    assert_eq!(theft_adv.text.mana_cost.as_deref(), Some("{1}{U}"));
    assert_eq!(theft_adv.text.type_line, "Instant — Adventure");
    assert_eq!(
        theft_adv.text.rules.as_deref(),
        Some("Return target nonland permanent an opponent controls to its owner's hand."),
        "the Adventure's own words without the reminder that follows them"
    );

    let giant_id = list.find("Bonecrusher Giant").expect("giant listed");
    let stomp_id = list.find("Stomp").expect("stomp listed");
    assert_eq!(
        list.get(giant_id).unwrap().adventure_box(),
        Some(AdventureBox::Permanent)
    );
    assert_eq!(
        list.get(stomp_id).unwrap().adventure_box(),
        Some(AdventureBox::Adventure)
    );
    assert!(
        list.plate("Bonecrusher Giant", None, true, 0).is_some(),
        "permanent face keeps its triggered ability plate"
    );
    assert!(
        list.plate("Stomp", None, true, 0).is_none(),
        "adventure spell face does not duplicate permanent ability plates"
    );

    let island = list.get(list.find("Island").unwrap()).unwrap();
    assert_eq!(island.adventure, None);
    assert_eq!(island.adventure_box(), None);
    assert!(!island.is_adventure_active());
}

/// Replay checks see the right card name even if the renderer uses its hand picture on the
/// stack. Check which rules box the board and full-size faces emphasize for each player.
#[test]
fn an_adventure_dims_only_the_uncast_half_on_the_stack() {
    use game_table::faces::{AdventureBox, Faces};
    use kit_ui::input::FaceSize;
    use vellum_protocol::protocol::{Side, ZoneName};

    let name = "Bonecrusher Giant";
    let mut list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let mut builder = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        builder.card(ZoneName::Stack, side, name);
        builder.card(ZoneName::Stack, side, "Stomp");
        builder.card(ZoneName::Battlefield, side, name);
    }
    builder.card(ZoneName::Hand, Side::YOU, name);
    builder.card(ZoneName::Exile, Side::YOU, name);
    let view = builder.build();
    let words = game_table::words::english();
    assert!(list.sync_view(&view, &words));
    assert!(!list.sync_view(&view, &words));
    let mut faces = Faces::new(list);
    for object in &view.objects {
        let id = faces.list().find_object(object).unwrap();
        faces.arrived(id, FaceSize::Board, id.0);
        let printed = object.printed_name().unwrap();
        let (face, layer) = faces.listed_board_of(object, printed);
        let expected = match (object.zone, printed) {
            (ZoneName::Stack, "Stomp") => AdventureBox::Adventure,
            (ZoneName::Stack, _) => AdventureBox::PermanentSpell,
            _ => AdventureBox::Permanent,
        };
        assert_eq!(layer, Some(id.0));
        assert_eq!(faces.list().find_in(object.zone, printed), Some(id));
        assert_eq!(face.unwrap().adventure_box(), Some(expected));
    }
}

/// Casting an Adventure card as its permanent appends a new stack face during play. While the
/// host is still preparing that layer, the stack card must keep the already-loaded ordinary face
/// instead of reverting to a placeholder.
#[test]
fn an_adventure_permanent_spell_keeps_its_face_while_stack_layer_loads() {
    use game_table::faces::{AdventureBox, Faces};
    use kit_ui::input::FaceSize;
    use vellum_protocol::protocol::{Side, ZoneName};

    let name = "Brazen Borrower";
    let mut list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let ordinary = list.find(name).unwrap();
    let mut builder = ViewBuilder::new();
    builder.card(ZoneName::Stack, Side::OPPONENT, name);
    let view = builder.build();
    let words = game_table::words::english();
    assert!(list.sync_view(&view, &words));
    let stack_id = list.find_object(&view.objects[0]).unwrap();
    assert_ne!(stack_id, ordinary);

    let mut faces = Faces::new(list);
    faces.arrived(ordinary, FaceSize::Board, 1);

    let (face, layer) = faces.listed_board_of(&view.objects[0], name);
    assert_eq!(layer, Some(1));
    assert_eq!(face.unwrap().adventure_box(), Some(AdventureBox::Permanent));

    faces.arrived(stack_id, FaceSize::Board, 2);
    let (face, layer) = faces.listed_board_of(&view.objects[0], name);
    assert_eq!(layer, Some(2));
    assert_eq!(
        face.unwrap().adventure_box(),
        Some(AdventureBox::PermanentSpell)
    );
}

/// The host downloads the scans of these faces first, so a card in the graveyard, or one the
/// viewer cannot see, is not among them.
#[test]
fn the_faces_in_view_are_the_hands_then_the_stack_then_the_battlefield() {
    use vellum_protocol::protocol::{Side, ZoneName};
    let names = ["Island", "Forest", "Swamp", "Mountain", "Plains"];
    let records = card_records_among(names, TokenMakers::NONE);
    let list = FaceList::from_records(&records);
    let mut builder = ViewBuilder::new();
    builder.card(ZoneName::Battlefield, Side::YOU, "Island");
    builder.card(ZoneName::Graveyard, Side::YOU, "Forest");
    builder.card(ZoneName::Stack, Side::OPPONENT, "Swamp");
    builder.card(ZoneName::Hand, Side::YOU, "Mountain");
    builder.card(ZoneName::Hand, Side::OPPONENT, "Plains").name = None;
    let view = builder.build();

    let faces: Vec<_> = list.in_view(&view).collect();
    let face = |name| list.find(name).unwrap();
    assert_eq!(faces, [face("Mountain"), face("Swamp"), face("Island")]);
}

/// The story checks geometry. Its tree cannot tell which scan layer the board drew.
#[test]
fn announced_modes_use_the_stack_face_for_both_seats() {
    use game_table::faces::Faces;
    use kit_ui::input::FaceSize;
    use vellum_protocol::protocol::{Side, ZoneName};

    let name = "Warping Wail";
    let records = card_records_among([name], TokenMakers::NONE);
    let mut list = FaceList::from_records(&records);
    let base = list.find(name).unwrap();
    let printed = list.get(base).unwrap().text.rules.clone().unwrap();
    let chosen = "Choose one —\n• Counter target sorcery spell.";
    let mut builder = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        builder.card(ZoneName::Stack, side, name).text = Some(chosen.to_owned());
    }
    builder.card(ZoneName::Hand, Side::YOU, name);
    let view = builder.build();
    assert!(list.sync_view(&view, &game_table::words::english()));
    let announced = list.find_object(&view.objects[0]).unwrap();
    assert_ne!(announced, base);
    let mut faces = Faces::new(list);
    faces.arrived(base, FaceSize::Board, 1);
    faces.arrived(announced, FaceSize::Board, 2);
    for object in &view.objects[..2] {
        let (face, layer) = faces.listed_board_of(object, name);
        assert_eq!(layer, Some(2));
        let face = face.unwrap();
        assert_eq!(face.mode.as_deref(), Some(chosen));
        assert_eq!(face.text.rules.as_ref(), Some(&printed));
    }
    assert_eq!(faces.listed_board_of(&view.objects[2], name).1, Some(1));
}

#[test]
fn declared_x_resolves_per_stack_spell_including_zero_and_modes() {
    use game_table::faces::{Faces, stack_spell_x};
    use kit_ui::input::FaceSize;
    use vellum_protocol::protocol::{Side, StackItem, ZoneName};

    let cards = ["Forth Eorlingas!", "Kozilek's Command", "Brainstorm"];
    let records = card_records_among(cards, TokenMakers::NONE);
    let mut list = FaceList::from_records(&records);
    let forth_base = list.find("Forth Eorlingas!").unwrap();
    let command_base = list.find("Kozilek's Command").unwrap();
    let brainstorm_base = list.find("Brainstorm").unwrap();

    let chosen_modes = "Choose two —\n• Target player creates X 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"\n• Exile up to X target cards from graveyards.";
    let mut builder = ViewBuilder::new();
    let forth_two = builder
        .card(ZoneName::Stack, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let forth_zero = builder
        .card(ZoneName::Stack, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let brainstorm = builder.card(ZoneName::Stack, Side::YOU, "Brainstorm").slot;
    let command_obj = builder.card(ZoneName::Stack, Side::OPPONENT, "Kozilek's Command");
    command_obj.text = Some(chosen_modes.to_owned());
    let command = command_obj.slot;
    let mut view = builder.build();
    let spell = |slot, x| StackItem::Spell {
        slot,
        targets: Vec::new(),
        x,
        paid: Vec::new(),
        taps_to_pay: None,
        count: 1,
    };
    view.stack = vec![
        spell(forth_two, Some(2)),
        spell(forth_zero, Some(0)),
        spell(brainstorm, Some(0)),
        spell(command, Some(2)),
    ];

    assert!(list.sync_view(&view, &game_table::words::english()));
    let face_two = list.find_object_in_view(&view.objects[0], &view).unwrap();
    let face_zero = list.find_object_in_view(&view.objects[1], &view).unwrap();
    let face_non_x = list.find_object_in_view(&view.objects[2], &view).unwrap();
    let face_modal = list.find_object_in_view(&view.objects[3], &view).unwrap();
    assert_ne!(face_two, forth_base);
    assert_ne!(face_zero, forth_base);
    assert_ne!(face_two, face_zero);
    assert_eq!(face_non_x, brainstorm_base);
    assert_ne!(face_modal, command_base);
    assert_eq!(list.get(face_two).unwrap().declared_x, Some(2));
    assert_eq!(list.get(face_zero).unwrap().declared_x, Some(0));
    assert_eq!(list.get(face_non_x).unwrap().declared_x, None);
    let modal_listed = list.get(face_modal).unwrap();
    assert_eq!(modal_listed.declared_x, Some(2));
    assert_eq!(modal_listed.mode.as_deref(), Some(chosen_modes));

    let mut faces = Faces::new(list);
    faces.arrived(forth_base, FaceSize::Board, 1);
    faces.arrived(face_two, FaceSize::Board, 2);
    faces.arrived(face_zero, FaceSize::Board, 3);
    assert_eq!(
        faces
            .listed_board_of_with_x(
                &view.objects[0],
                "Forth Eorlingas!",
                stack_spell_x(&view, forth_two),
            )
            .1,
        Some(2)
    );
    assert_eq!(
        faces
            .listed_board_of_with_x(
                &view.objects[1],
                "Forth Eorlingas!",
                stack_spell_x(&view, forth_zero),
            )
            .1,
        Some(3)
    );
}

#[test]
fn declared_x_waits_for_x_prompt_and_survives_playback() {
    use game_table::faces::stack_spell_x;
    use vellum_protocol::DecisionId;
    use vellum_protocol::prompt::Purpose;
    use vellum_protocol::protocol::{DecisionView, Kind, Side, StackItem, Status, Why, ZoneName};
    use vellum_protocol::script::Act;
    use vellum_protocol::testing;

    let records = card_records_among(["Forth Eorlingas!"], TokenMakers::NONE);
    let mut builder = ViewBuilder::new();
    let lower = builder
        .card(ZoneName::Stack, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let top = builder
        .card(ZoneName::Stack, Side::YOU, "Forth Eorlingas!")
        .slot;
    let mut choosing = builder.build();
    choosing.stack = vec![
        StackItem::Spell {
            slot: lower,
            targets: Vec::new(),
            x: Some(2),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        },
        StackItem::Spell {
            slot: top,
            targets: Vec::new(),
            x: None,
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        },
    ];
    choosing.status = Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: vellum_protocol::SessionId(1),
                seq: 1,
            },
            kind: Kind::Priority,
            candidates: Vec::new(),
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(testing::prompt(
                Purpose::X,
                "Select a value for X.",
                Vec::new(),
                testing::one_pick(),
            )),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: true,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    };
    assert_eq!(stack_spell_x(&choosing, top), None);
    assert_eq!(stack_spell_x(&choosing, lower), Some(2));

    let mut playback_list = FaceList::from_records(&records);
    let mut resolved_builder = ViewBuilder::new();
    let gy_slot = resolved_builder
        .card(ZoneName::Graveyard, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let mut resolved = resolved_builder.build();
    let mut stack_obj = resolved.objects[0].clone();
    stack_obj.zone = ZoneName::Stack;
    let mut script = testing::ScriptBuilder::default();
    script.beat([Act::Fly {
        from: ZoneName::Hand,
        why: Why::Cast,
        object: stack_obj.clone(),
        at: None,
        item: Some(StackItem::Spell {
            slot: gy_slot,
            targets: Vec::new(),
            x: Some(4),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        }),
        origin: None,
    }]);
    resolved.script = Some(script.build());
    assert!(playback_list.sync_view(&resolved, &game_table::words::english()));
    let playback_face = playback_list
        .find_object_with_x(&stack_obj, Some(4))
        .unwrap();
    assert_eq!(
        playback_list.get(playback_face).unwrap().declared_x,
        Some(4)
    );
}

/// A Case has its "Solved" ability only once it is solved (CR 720.3c), so until then its face says
/// which paragraphs hold, and the host dims the other.
#[test]
fn an_unsolved_case_dims_its_solved_paragraph() {
    use vellum_protocol::protocol::{DesignationView, Side, ZoneName};

    let name = "Case of the Crimson Pulse";
    let mut list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    list.add_plates();
    let base = list.find(name).unwrap();
    let mut builder = ViewBuilder::new();
    for designation in [DesignationView::Unsolved, DesignationView::Solved] {
        let case = builder.card(ZoneName::Battlefield, Side::YOU, name);
        case.designations = vec![designation];
    }
    builder.card(ZoneName::Hand, Side::YOU, name);
    let view = builder.build();
    assert!(list.sync_view(&view, &game_table::words::english()));
    assert!(!list.sync_view(&view, &game_table::words::english()));
    // The ability that solves it is the second trigger and wears its own paragraph on the stack.
    for (nth, lead) in [(0, "When this Case"), (1, "To solve"), (2, "Solved")] {
        let plate = list.plate(name, None, true, nth).expect("a trigger plate");
        let says = &list.get(plate).unwrap().plate.as_ref().unwrap().rules;
        assert!(says.starts_with(lead), "{nth}: {says}");
    }
    let [unsolved, solved, in_hand] =
        [0, 1, 2].map(|nth| list.find_object(&view.objects[nth]).unwrap());
    assert_ne!(unsolved, base);
    assert_eq!((solved, in_hand), (base, base));
    let face = list.get(unsolved).unwrap();
    let printed: Vec<_> = face.text.rules.as_deref().unwrap().lines().collect();
    let held: Vec<_> = face.mode.as_deref().unwrap().lines().collect();
    assert_eq!(held, printed[..2]);
    assert!(printed[2].starts_with("Solved \u{2014} "));
}
