//! Card faces: the client lists the match's faces from the card records it is given, and draws
//! each card from its face's layer once the face has arrived (docs/vellum-3d.md, "Card faces").

use app_client::Input;
use app_client::{Client, Config};
use game_hud::art::spinner;
use game_probe::agent::{FaceRetention, blank_cards};
use game_table::faces::{CARD_BACK, FaceList};
use game_table::table::labels::LOADING;
use kit_frame::frame::{Frame, Material, Role, StateBits, TextureArray, Vfx, sprites};
use kit_probe::agent::{Context, Judged, Rule};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{AssetReady, FaceId, FaceSize, IconCell, Insets, Lifecycle, Size, Tier};
use vellum_card_records::{CardRecords, TokenMakers, card_records_among};
use vellum_protocol::protocol::{Side, StackItem, ZoneName};
use vellum_protocol::script::Reset;
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder, script};

const MS: u64 = 1_000_000;

const SIZE: Size = Size {
    width: 1440.0,
    height: 900.0,
};

/// The sample view, with both seats' cards, and the card records of every name it shows.
fn sample() -> (ViewBuilder, CardRecords) {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let view = builder.build();
    let names = view.objects.iter().filter_map(|o| o.name.as_deref());
    let records = card_records_among(names, TokenMakers::NONE);
    (builder, records)
}

/// A client given the sample's card records and view, and then `faces`.
fn client(faces: impl FnOnce(&FaceList) -> Vec<AssetReady>) -> Client {
    let (builder, records) = sample();
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: SIZE,
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Cards(Box::new(records)));
    for ready in faces(client.faces()) {
        client.handle(Input::Device(DeviceInput::Assets(ready)));
    }
    client.handle(Input::Update(Box::new(builder.update())));
    client
}

fn board(face: FaceId, layer: u16) -> AssetReady {
    AssetReady::Face {
        face,
        size: FaceSize::Board,
        layer,
    }
}

/// The face layer of each card named `name`, and how many card draw records sample `layer`.
fn layers(frame: &Frame, name: &str, layer: u16) -> (Vec<Option<u16>>, usize) {
    let faces: Vec<_> = frame
        .resolved
        .iter()
        .filter(|r| r.role == Role::Card && frame.name(r.name) == name)
        .map(|r| r.face)
        .collect();
    assert!(!faces.is_empty(), "the frame draws no {name}");
    let draws = frame
        .draws
        .iter()
        // An opaque card's soft edge is a second record of the card material; count the faces.
        .filter(|d| d.material == Material::Card as u8 && !d.is_edge_only() && d.layer == layer)
        .count();
    (faces, draws)
}

fn blank(frame: &Frame) -> Vec<String> {
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: SIZE,
        safe_area: Insets::default(),
        at: 0,
    };
    blank_cards(frame, &context)
        .iter()
        .inspect(|fault| assert_eq!(fault.rule, Rule::BlankCard))
        .map(|fault| fault.elements[0].locator.clone())
        .collect()
}

/// Where a made-up icon page holds the three layers of the card-size spinner.
fn spinner_cells() -> AssetReady {
    let cells = (spinner::CARD_LAYERS.iter().zip(0u16..))
        .map(|(layer, nth)| IconCell {
            icon: layer.icon,
            size: spinner::CARD_SIZE,
            rect: [nth * 128, 0, 128, 128],
            shadow: 0,
        })
        .collect();
    AssetReady::Icons { page: 1, cells }
}

/// How many spinners `frame` draws: the icon records of the spinner's head, the last layer.
fn spinners(frame: &Frame) -> usize {
    let head = [256, 0, 128, 128];
    (frame.draws.iter())
        .filter(|d| d.material == Material::Icon as u8 && d.uv == head)
        .count()
}

/// The cards `frame` draws face up whose scans are loading, and how many shimmers it draws over
/// art boxes: `Vfx::ArtLoading` in the Enhanced tier, a soft disc of light in the Baseline tier.
fn loading(frame: &Frame) -> (usize, usize) {
    let cards = frame
        .resolved
        .iter()
        .filter(|r| r.role == Role::Card && r.state.has(LOADING))
        .count();
    let shimmers = frame
        .draws
        .iter()
        .filter(|d| {
            (d.is_vfx() && d.uv[0] == Vfx::ArtLoading as u16)
                || (d.material == Material::Glow as u8 && d.uv == sprites::DISC.rect)
        })
        .count();
    (cards, shimmers)
}

#[test]
fn a_face_that_has_not_arrived_leaves_its_cards_on_layer_zero_loading() {
    for tier in [Tier::Baseline, Tier::Enhanced] {
        let mut client = client(|_| vec![spinner_cells()]);
        client.handle(Input::Device(DeviceInput::Tier(tier)));
        let frame = client.frame(0);
        let (faces, _) = layers(frame, "Island", 0);
        assert!(faces.iter().all(Option::is_none));
        let cards = frame
            .resolved
            .iter()
            .filter(|r| r.role == Role::Card)
            .count();
        assert_eq!(
            layers(frame, "Island", 0).1,
            cards,
            "every card is drawn from layer 0"
        );
        let face_up = frame
            .resolved
            .iter()
            .filter(|r| {
                r.role == Role::Card
                    && !r.state.has(StateBits::FACE_DOWN)
                    && !frame.name(r.name).is_empty()
            })
            .count();
        assert!(face_up > 0);
        assert_eq!(loading(frame), (face_up, face_up), "{tier:?}");
        assert_eq!(
            spinners(frame),
            face_up,
            "a spinner on each loading card, {tier:?}"
        );
        assert_eq!(
            blank(frame),
            Vec::<String>::new(),
            "a loading card is not blank"
        );
        assert!(frame.ambient_motion, "the shimmer moves");
    }
}

#[test]
fn a_scan_arriving_fades_its_shimmer_and_a_cached_scan_shows_none() {
    let mut client = client(|_| vec![spinner_cells()]);
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    let (before, _) = loading(client.frame(0));
    for ready in client.faces().all_ready().collect::<Vec<_>>() {
        client.handle(Input::Device(DeviceInput::Assets(ready)));
    }
    let fading = client.frame(16 * MS);
    let (cards, shimmers) = loading(fading);
    assert_eq!(cards, 0, "no card is loading once its scan is there");
    assert_eq!(shimmers, before, "each shimmer fades out where it was");
    assert_eq!(spinners(fading), before, "each spinner fades with it");
    let fade = |frame: &Frame| {
        (frame.draws.iter())
            .find(|d| d.is_vfx() && d.uv[0] == Vfx::ArtLoading as u16)
            .map(|d| d.params[1])
    };
    let half = fade(client.frame(16 * MS + 175 * MS)).expect("still fading");
    assert!((0.4..0.6).contains(&half), "{half}");
    assert_eq!(loading(client.frame(MS * 1000)), (0, 0), "faded out");
    assert_eq!(
        spinners(client.frame(MS * 1000)),
        0,
        "no spinner once faded"
    );

    let mut cached = self::client(|list| list.all_ready().chain([spinner_cells()]).collect());
    cached.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    assert_eq!(loading(cached.frame(0)), (0, 0));
    assert_eq!(
        spinners(cached.frame(0)),
        0,
        "a cached scan shows no spinner"
    );
}

#[test]
fn held_scans_load_in_four_waves() {
    let mut client = client(|list| list.all_ready().collect());
    assert_eq!(loading(client.frame(0)).0, 0);
    client.hold_scans(400 * MS);
    let all = loading(client.frame(0)).0;
    assert!(all > 1, "every card the seat sees loads again");
    let deliver = |client: &mut Client| {
        for ready in client.faces().all_ready().collect::<Vec<_>>() {
            client.handle(Input::Device(DeviceInput::Assets(ready)));
        }
    };
    deliver(&mut client);
    assert_eq!(
        loading(client.frame(MS)).0,
        all,
        "the host's scans are turned away"
    );
    client.frame(250 * MS);
    deliver(&mut client);
    let later = loading(client.frame(251 * MS)).0;
    assert!(0 < later && later < all, "{later} of {all}");
    client.frame(400 * MS);
    deliver(&mut client);
    assert_eq!(loading(client.frame(401 * MS)).0, 0);
}

#[test]
fn a_face_arriving_gives_its_cards_that_layer() {
    let mut client = client(|list| vec![board(list.find("Island").unwrap(), 7)]);
    let frame = client.frame(0);
    let (faces, draws) = layers(frame, "Island", 7);
    assert!(faces.iter().all(|&face| face == Some(7)), "{faces:?}");
    assert_eq!(draws, faces.len(), "each Island is drawn from layer 7");
    assert!(blank(frame).is_empty());
    assert!(
        loading(frame).0 > 0,
        "the faces that have not arrived are still loading"
    );
}

/// A view that reaches the client before the records of its cards draws them as the card back,
/// with no shimmer, so the client reports each such name once for the host to journal. With the
/// records, it reports none.
#[test]
fn a_view_without_its_records_reports_each_faceless_name_once() {
    let (builder, records) = sample();
    let mut bare = Client::new(crate::test_data::data(), Config::LARGEST);
    bare.handle(Input::Update(Box::new(builder.update())));
    bare.handle(Input::Update(Box::new(builder.update())));
    let mut reported = bare.take_faceless();
    let named = reported.len();
    reported.sort();
    reported.dedup();
    assert!(named > 0, "the sample names cards");
    assert_eq!(reported.len(), named, "each name is reported once");
    assert!(bare.take_faceless().is_empty(), "a name is taken once");
    let mut given = Client::new(crate::test_data::data(), Config::LARGEST);
    given.handle(Input::Cards(Box::new(records)));
    given.handle(Input::Update(Box::new(builder.update())));
    assert_eq!(given.take_faceless(), Vec::<String>::new());
}

#[test]
fn no_card_is_blank_once_every_face_has_arrived() {
    let mut client = client(|list| list.all_ready().collect());
    assert_eq!(blank(client.frame(0)), Vec::<String>::new());
}

/// The names of the cards `frame` draws face up, each once, in the order first drawn.
fn drawn_names(frame: &Frame) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for resolved in frame.resolved.iter().filter(|r| r.role == Role::Card) {
        let name = frame.name(resolved.name);
        if !name.is_empty() && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    names
}

#[test]
fn low_memory_forgets_full_size_faces_and_keeps_the_tier_at_baseline() {
    let mut client = client(|_| Vec::new());
    let names = drawn_names(client.frame(0));
    assert!(names.len() >= 3, "the sample draws three cards: {names:?}");
    let faces: Vec<FaceId> = names[..3]
        .iter()
        .map(|name| client.faces().find(name).expect("a drawn card has a face"))
        .collect();
    for (layer, &face) in (10..).zip(&faces) {
        client.handle(Input::Device(DeviceInput::Assets(board(face, layer))));
    }
    for (layer, &face) in (0..).zip(&faces[..2]) {
        client.handle(Input::Device(DeviceInput::Assets(AssetReady::Face {
            face,
            size: FaceSize::Full,
            layer,
        })));
    }
    assert_eq!(client.face_layers().full_layer_of(faces[1]), Some(1));
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    assert_eq!(client.tier(), Tier::Enhanced);

    client.handle(Input::Device(DeviceInput::Lifecycle(Lifecycle::LowMemory)));
    let layers_of = |client: &Client, face| {
        let layers = client.face_layers();
        (layers.board_layer_of(face), layers.full_layer_of(face))
    };
    for (layer, &face) in (10..).zip(&faces) {
        assert_eq!(layers_of(&client, face), (Some(layer), None));
    }
    assert_eq!(client.tier(), Tier::Baseline);
    let frame = client.frame(1);
    for (layer, name) in (10..).zip(&names[..2]) {
        let (drawn, records) = layers(frame, name, layer);
        assert!(
            drawn.iter().all(|&face| face == Some(layer)),
            "{name}: {drawn:?}"
        );
        assert!(
            records >= drawn.len(),
            "each {name} is drawn from layer {layer}"
        );
    }

    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    assert_eq!(
        client.tier(),
        Tier::Baseline,
        "the tier stays Baseline after low memory"
    );
}

#[test]
fn an_ability_on_the_stack_has_a_plate_face_of_its_own_beside_its_source_s() {
    let records = card_records_among(
        ["Snapcaster Mage", "Teferi, Time Raveler"],
        TokenMakers::NONE,
    );
    let list = FaceList::from_records(&records);
    let snapcaster = list.find("Snapcaster Mage").unwrap();
    let plate = list
        .plate("Snapcaster Mage", None, true, 0)
        .expect("its trigger has a plate");
    assert_ne!(plate, snapcaster);
    let listed = list.get(plate).unwrap();
    assert_eq!(listed.image, list.get(snapcaster).unwrap().image);
    assert!(listed.plate.as_ref().unwrap().rules.starts_with("When"));
    // A plate is found by its kind and its place among that kind's paragraphs.
    assert!(list.plate("Snapcaster Mage", None, false, 0).is_none());
    assert!(list.plate("Teferi, Time Raveler", None, false, 1).is_some());
    assert!(list.plate("Teferi, Time Raveler", None, false, 2).is_none());
}

/// Whether each card draw record of `frame` samples the full-size array, and its layer.
fn card_draws(frame: &Frame) -> Vec<(bool, u16)> {
    (frame.draws.iter())
        .filter(|d| d.material == Material::Card as u8)
        .map(|d| (d.flags & 0b11 == TextureArray::FullFaces as u8, d.layer))
        .collect()
}

#[test]
fn hand_and_stack_cards_draw_their_full_frame_and_permanents_their_battlefield_frame() {
    // The web interface draws the full frame, with the cost, type line and rules text, in the
    // hand and on the stack, and the battlefield frame on the battlefield (`Card.tsx`). A face's
    // board-size picture is the battlefield frame, so the hand and the stack ask for full size.
    let mut client = client(|list| list.all_ready().collect());
    client.frame(0);
    let wanted: Vec<FaceId> = client.wanted_faces().collect();
    let find = |client: &Client, name| client.faces().find(name).unwrap();
    assert_eq!(wanted.first(), Some(&CARD_BACK), "{wanted:?}");
    // The host's asset workers keep these faces' full-size layers while they are shown.
    assert_eq!(client.shown_full_faces(), wanted.as_slice());
    for name in ["Lightning Bolt", "Counterspell", "Memory Lapse", "Plains"] {
        assert!(wanted.contains(&find(&client, name)), "{name}: {wanted:?}");
    }
    for name in ["Serra Angel", "Pacifism", "Brainstorm"] {
        assert!(!wanted.contains(&find(&client, name)), "{name}: {wanted:?}");
    }
    assert_eq!(
        wanted[1],
        find(&client, "Lightning Bolt"),
        "the stack is asked for before the hand"
    );
    let full: Vec<(FaceId, u16)> = wanted.iter().copied().zip(100..).collect();
    for &(face, layer) in &full {
        client.handle(Input::Device(DeviceInput::Assets(AssetReady::Face {
            face,
            size: FaceSize::Full,
            layer,
        })));
    }
    let draws = card_draws(client.frame(1));
    let full_layer = |name| {
        full.iter()
            .find(|(f, _)| *f == find(&client, name))
            .unwrap()
            .1
    };
    for name in ["Lightning Bolt", "Counterspell"] {
        assert!(
            draws.contains(&(true, full_layer(name))),
            "{name} is drawn from its full-size layer: {draws:?}"
        );
    }
    let angel = find(&client, "Serra Angel");
    assert!(
        draws.contains(&(false, angel.0)),
        "Serra Angel is drawn from its board-size layer: {draws:?}"
    );
}

/// A trigger on the stack whose words are not a paragraph of its source's printed text of their
/// own, such as the delayed trigger that Teferi, Hero of Dominaria's +1 creates, has no plate
/// face, so the table draws it with its source's face. The client asked only for plate faces at
/// full size, so on the desktop that trigger stayed drawn from its source's board-size face,
/// enlarged to the stack's size, and looked blurry. The face it is drawn with must be the one
/// asked for at full size, and it must then be drawn from the full-size array.
#[test]
fn a_trigger_with_no_plate_face_is_drawn_from_its_source_s_full_size_face() {
    let name = "Teferi, Hero of Dominaria";
    let mut builder = ViewBuilder::new();
    let teferi = builder.card(ZoneName::Battlefield, Side::YOU, name).slot;
    let mut update = builder.update();
    update.view.stack.push(StackItem::Ability {
        door: None,
        source: Some(teferi),
        ability: 0,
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
        controller: Side::YOU,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    });
    // A view's stack names no ability, so its number comes from the script.
    update.view.script = Some(script(
        Some(Reset { abilities: vec![1] }),
        Vec::new(),
        Vec::new(),
    ));
    let records = card_records_among([name], TokenMakers::NONE);
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: SIZE,
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Cards(Box::new(records)));
    let ready: Vec<AssetReady> = client.faces().all_ready().collect();
    for ready in ready {
        client.handle(Input::Device(DeviceInput::Assets(ready)));
    }
    client.handle(Input::Update(Box::new(update)));
    let face = client.faces().find(name).unwrap();
    assert!(
        client.faces().plate(name, None, true, 0).is_none(),
        "the trigger has no plate face"
    );
    client.frame(0);
    let wanted: Vec<FaceId> = client.wanted_faces().collect();
    assert_eq!(
        wanted,
        [CARD_BACK, face],
        "the faces asked for at full size"
    );
    for (face, layer) in wanted.into_iter().zip(100..) {
        client.handle(Input::Device(DeviceInput::Assets(AssetReady::Face {
            face,
            size: FaceSize::Full,
            layer,
        })));
    }
    let draws = card_draws(client.frame(1));
    assert!(
        draws.contains(&(true, 101)),
        "the trigger is drawn from its source's full-size layer: {draws:?}"
    );
}

/// Builds a follow-up update that moves one of the viewer's visible hand cards to the graveyard
/// and reveals `revealed` in the opponent's graveyard while keeping the opponent's hidden hand.
fn reveal_and_zone_change_update(
    initial: &vellum_protocol::GameUpdate,
    revealed: &str,
) -> (vellum_protocol::GameUpdate, String) {
    let mut next = initial.clone();
    let moved = next
        .view
        .objects
        .iter_mut()
        .find(|o| o.zone == ZoneName::Hand && o.owner == Side::YOU && o.name.is_some())
        .expect("sample has a visible card in the viewer's hand");
    moved.zone = ZoneName::Graveyard;
    let moved_name = moved.name.clone().unwrap();
    let mut revealed_obj = next
        .view
        .objects
        .iter()
        .find(|o| o.zone == ZoneName::Battlefield && o.name.is_some())
        .cloned()
        .expect("sample has a battlefield card");
    let next_slot = next
        .view
        .objects
        .iter()
        .map(|o| o.slot.0)
        .max()
        .unwrap_or(0)
        + 1;
    revealed_obj.slot = vellum_protocol::protocol::ObjectId(next_slot);
    revealed_obj.owner = Side::OPPONENT;
    revealed_obj.controller = Side::OPPONENT;
    revealed_obj.zone = ZoneName::Graveyard;
    revealed_obj.name = Some(revealed.to_owned());
    revealed_obj.printing = None;
    revealed_obj.token_printing = None;
    revealed_obj.cost = None;
    revealed_obj.type_line = None;
    revealed_obj.text = None;
    next.view.objects.push(revealed_obj);
    next.view.script = Some(ScriptBuilder::reset().build());
    (next, moved_name)
}

fn check_context(at: u64) -> Context {
    Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: SIZE,
        safe_area: Insets::default(),
        at,
    }
}

/// Across a mid-game zone change and an unrelated newly revealed card, already-visible cards must
/// keep their rendered faces on the intermediate frame before the new card's scan lands, while
/// intentionally hidden cards stay face-down and the newly revealed card is allowed to load.
/// Replacing the face list with `Input::Cards` instead of extending it with `Input::MoreCards`
/// wipes existing layers to `LOADING` placeholders: the stateless `blank_cards` check misses that
/// intermediate frame, whereas `FaceRetention` rejects it with `Rule::BlankCard`.
#[test]
fn visible_cards_keep_their_faces_across_mid_game_reveal_and_zone_change() {
    let (builder, initial_records) = sample();
    let initial_update = builder.update();
    let revealed = "Dark Ritual";
    assert!(
        !initial_records.cards.contains_key(revealed),
        "pick a card absent from the initial face list"
    );
    let (next_update, moved_name) = reveal_and_zone_change_update(&initial_update, revealed);

    let extra_records = card_records_among([revealed], TokenMakers::NONE);
    let mut merged_records = initial_records.clone();
    merged_records.cards.extend(extra_records.cards.clone());
    merged_records.tokens.extend(extra_records.tokens.clone());
    merged_records
        .printings
        .extend(extra_records.printings.clone());

    let start_warm = || {
        let mut c = Client::new(crate::test_data::data(), Config::LARGEST);
        c.handle(Input::Device(DeviceInput::Surface {
            size: SIZE,
            scale: 2.0,
            safe_area: Insets::default(),
        }));
        c.handle(Input::Cards(Box::new(initial_records.clone())));
        for ready in c.faces().all_ready().collect::<Vec<_>>() {
            c.handle(Input::Device(DeviceInput::Assets(ready)));
        }
        c.handle(Input::Update(Box::new(initial_update.clone())));
        let mut retention = FaceRetention::default();
        let mut tally = Judged::default();
        let mut faults = Vec::new();
        let first = c.frame(0);
        // Confirm the sample includes an intentionally hidden card that draws with face: None.
        assert!(
            first.resolved.iter().any(|r| {
                r.role == Role::Card && r.state.has(StateBits::FACE_DOWN) && r.face.is_none()
            }),
            "sample should include an intentionally hidden face-down card"
        );
        retention.check(first, &check_context(0), &mut tally, &mut faults);
        assert!(faults.is_empty(), "warm start has no faults: {faults:?}");
        (c, retention)
    };

    // Fixed path: Input::MoreCards appends Dark Ritual without wiping existing faces. On the
    // intermediate frame before Dark Ritual's scan lands, existing cards (including the card that
    // moved from hand to graveyard) keep their faces and Dark Ritual is a valid loading state.
    let (mut extended, mut retention) = start_warm();
    extended.handle(Input::MoreCards(Box::new(extra_records)));
    extended.handle(Input::Update(Box::new(next_update.clone())));
    let mid_ok = extended.frame(MS);
    assert!(blank(mid_ok).is_empty());
    let mut tally = Judged::default();
    let mut faults = Vec::new();
    retention.check(mid_ok, &check_context(MS), &mut tally, &mut faults);
    assert!(
        faults.is_empty(),
        "extending faces must keep visible faces across reveal and zone change ({moved_name}): {faults:?}"
    );
    let bolt_face = extended
        .faces()
        .find(revealed)
        .expect("revealed face listed");
    extended.handle(Input::Device(DeviceInput::Assets(board(
        bolt_face,
        bolt_face.0,
    ))));
    let after_ok = extended.frame(2 * MS);
    retention.check(after_ok, &check_context(2 * MS), &mut tally, &mut faults);
    assert!(faults.is_empty(), "loaded reveal has no faults: {faults:?}");

    // Regression path (pre-fix behavior): Input::Cards replaces the face list, wiping all
    // uploaded layers to LOADING placeholders. Stateless blank_cards misses this intermediate
    // frame, while FaceRetention rejects it with Rule::BlankCard.
    let (mut replaced, mut retention) = start_warm();
    replaced.handle(Input::Cards(Box::new(merged_records)));
    replaced.handle(Input::Update(Box::new(next_update)));
    let mid_bad = replaced.frame(MS);
    assert!(
        blank(mid_bad).is_empty(),
        "stateless blank_cards misses LOADING placeholders after face replacement"
    );
    let mut tally = Judged::default();
    let mut faults = Vec::new();
    retention.check(mid_bad, &check_context(MS), &mut tally, &mut faults);
    assert!(
        !faults.is_empty() && faults.iter().all(|f| f.rule == Rule::BlankCard),
        "FaceRetention must flag reverted visible cards with Rule::BlankCard: {faults:?}"
    );
    assert!(
        faults.iter().any(|f| f.message.contains("Island")),
        "expected battlefield Island in FaceRetention faults: {faults:?}"
    );
}
