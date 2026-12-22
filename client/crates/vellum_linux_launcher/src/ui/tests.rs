use super::*;
use crate::tests::Folder;
use vellum_update::BootstrapStage;

fn welcome(folder: &Folder) -> Screen {
    Screen::Welcome(Location::new(
        folder.0.clone(),
        &folder.0.join("Games/Vellum"),
    ))
}

#[test]
fn editing_probes_without_creating_directories_or_following_home_links_outside() {
    let home = Folder::new("location");
    std::os::unix::fs::symlink("/", home.0.join("outside")).unwrap();
    let Screen::Welcome(mut loc) = welcome(&home) else {
        unreachable!()
    };
    assert_eq!(loc.text, "~/Games/Vellum");
    assert!(loc.status.is_ok());
    assert!(!home.0.join("Games").exists());
    for path in ["../tmp", "~/../tmp", "~/outside/tmp", "relative"] {
        loc.selected = true;
        loc.edit(path, false, false);
        assert!(loc.status.is_err(), "{path}");
    }
    loc.selected = true;
    loc.edit("~/Jeux à moi", false, false);
    loc.left();
    loc.edit("", true, false);
    loc.right();
    loc.edit("ne", false, false);
    assert_eq!(loc.status.unwrap().0, home.0.join("Jeux à mine"));
}

#[test]
fn browse_selects_a_folder_on_another_drive_and_checks_it_before_installing() {
    let home = Folder::new("browse");
    let drive = Folder::new("other drive");
    let mut screen = welcome(&home);
    assert_eq!(screen.hit((431, 184)), Some(Action::Browse));
    let Screen::Welcome(loc) = &mut screen else {
        unreachable!()
    };
    assert_eq!(loc.browse_from(), home.0);
    let dir = drive.0.join("Jeux à moi");
    std::fs::create_dir(&dir).unwrap();
    browse::Picker::simulate(loc, None);
    assert_eq!(loc.text, "~/Games/Vellum");
    browse::Picker::simulate(loc, Some(&dir));
    assert_eq!(loc.browse_from(), dir);
    assert_eq!(loc.text, dir.to_str().unwrap());
    assert_eq!(loc.cursor, loc.text.len());
    assert_eq!(screen.check(Action::Install, |_| true), Some(dir));
}

#[test]
fn continuing_after_a_warning_cannot_override_a_bad_destination() {
    let folder = Folder::new("changed-path");
    let mut screen = welcome(&folder);
    assert!(screen.check(Action::Install, |_| false).is_none());
    let host = folder.0.join("Games/Vellum");
    std::fs::remove_dir(&host).unwrap();
    std::os::unix::fs::symlink("/", &host).unwrap();
    assert!(screen.check(Action::Proceed, |_| false).is_none());
    assert!(matches!(screen, Screen::Welcome(loc) if loc.status.is_err()));
}

#[test]
fn warnings_offer_all_commands_and_allow_retry_or_override() {
    for (i, command) in ["sudo apt install", "sudo dnf install", "sudo pacman -S"]
        .iter()
        .enumerate()
    {
        let folder = Folder::new("warning");
        let mut screen = welcome(&folder);
        assert_eq!(screen.hit((410, 305)), Some(Action::Install));
        assert!(screen.check(Action::Install, |_| false).is_none());
        assert_eq!(screen.hit((200, 305)), Some(Action::Retry));
        assert_eq!(screen.hit((400, 305)), Some(Action::Proceed));
        let Screen::Warning {
            package, report, ..
        } = &mut screen
        else {
            panic!("missing warning")
        };
        *package = i;
        let expected = report.commands()[i].clone();
        assert!(expected.starts_with(command));
        assert_eq!(screen.copy_text(), Some(expected));
        assert!(screen.check(Action::Retry, |_| false).is_none());
        let action = if i == 0 {
            Action::Retry
        } else {
            Action::Proceed
        };
        assert_eq!(
            screen.check(action, |_| i == 0),
            Some(folder.0.join("Games/Vellum"))
        );
        assert!(matches!(screen, Screen::Download(Progress::Checking)));
        assert_eq!(screen.hit((410, 305)), Some(Action::Close));
        match i {
            0 => {
                screen.finish(&Ok(()));
                assert!(matches!(screen, Screen::Done));
            }
            1 => {
                screen.finish::<()>(&Err(failed("Network error")));
                assert_eq!(screen.copy_text().as_deref(), Some("Network error"));
            }
            _ => {
                screen.finish::<()>(&Err(BootstrapError::Cancelled));
                assert!(matches!(screen, Screen::Cancelled));
            }
        }
    }
}

#[test]
fn software_frames_show_the_icon_and_download_fraction() {
    let folder = Folder::new("frames");
    let assets = Assets::new();
    let _ = assets.icon();
    let mut screen = welcome(&folder);
    if let Screen::Welcome(loc) = &mut screen {
        assets.place_cursor(loc, 46);
        assert_eq!(loc.cursor, 0);
        assets.place_cursor(loc, 360);
        assert_eq!(loc.cursor, loc.text.len());
    }
    let mut pixels = vec![0; (WIDTH * HEIGHT * 4) as usize];
    for name in ["welcome", "warning", "progress", "error"] {
        let mut canvas = Canvas::new(&mut pixels, WIDTH * 2, HEIGHT * 2, &assets);
        canvas.paint(&screen, None, "", 0.25, 0.0);
        let at = |x: usize, y: usize| pixels[(y * 2 * WIDTH as usize + x) * 2];
        assert_ne!(at(54, 48), at(5, 48));
        for (action, rect) in screen.buttons() {
            assert!(rect.0 + rect.2 <= WIDTH && rect.1 + rect.3 <= HEIGHT);
            assert_eq!(
                screen.hit((rect.0 + rect.2 / 2, rect.1 + rect.3 / 2)),
                Some(action)
            );
        }
        match name {
            "welcome" => {
                screen.check(Action::Install, |_| false);
            }
            "warning" => {
                screen.check(Action::Proceed, |_| false);
                let progress = Progress::Game(BootstrapStage::Downloading {
                    downloaded_bytes: 5 << 20,
                    total_bytes: 20 << 20,
                    files_done: 1,
                    files_total: 4,
                });
                let status = Status::from(&progress);
                assert_eq!(status.text, "Downloading Vellum... 5.0 / 20.0 MB");
                assert_eq!(status.fraction, Some(0.25));
                screen = Screen::Download(progress);
            }
            "progress" => {
                assert_eq!(at(38, 217), at(140, 217));
                assert_ne!(at(140, 217), at(150, 217));
                screen.finish::<()>(&Err(failed("Could not connect to the update server.")));
            }
            _ => assert!(matches!(screen, Screen::Error(_))),
        }
    }
}

#[test]
fn only_an_enabled_install_button_lights_up_on_hover() {
    let folder = Folder::new("hover");
    let assets = Assets::new();
    let mut screen = welcome(&folder);
    let render = |screen: &Screen, hover| {
        let mut pixels = vec![0; (WIDTH * HEIGHT) as usize];
        Canvas::new(&mut pixels, WIDTH, HEIGHT, &assets).paint(screen, hover, "", 0.0, 0.0);
        // Compare the two points on the top rim where the pointer moves.
        let rim = &pixels[(288 * WIDTH) as usize..];
        (rim[410], rim[460])
    };
    let install = Some((Action::Install, 410));
    let hovered = render(&screen, install);
    assert_ne!(hovered, render(&screen, None));
    assert_ne!(hovered, render(&screen, Some((Action::Install, 460))));
    let Screen::Welcome(loc) = &mut screen else {
        unreachable!()
    };
    loc.selected = true;
    loc.edit("~/../tmp", false, false);
    assert!(loc.status.is_err());
    assert_eq!(render(&screen, None), render(&screen, install));
}
