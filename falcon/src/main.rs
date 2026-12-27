#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod update;

use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::rc::Rc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

slint::include_modules!();

/// Amber square with a dark "F", drawn in code so no asset file is needed.
fn tray_image() -> Icon {
    let mut px = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32 {
        for x in 0..32 {
            let f = ((10..15).contains(&x) && (7..26).contains(&y))
                || ((15..23).contains(&x) && ((7..11).contains(&y) || (15..19).contains(&y)));
            px.extend_from_slice(if f { &[25, 26, 31, 255] } else { &[232, 163, 61, 255] });
        }
    }
    Icon::from_rgba(px, 32, 32).expect("valid icon")
}

fn show(ui: slint::Weak<App>) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = ui.upgrade() {
            let _ = ui.show();
            ui.window().set_minimized(false);
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let guard = single_instance::SingleInstance::new("falcon-app")?;
    if !guard.is_single() {
        return Ok(()); // already running in the tray
    }
    if let Some(exe) = update::apply() {
        drop(guard);
        std::process::Command::new(exe).spawn()?;
        return Ok(());
    }

    let ui = App::new()?;
    let names: Vec<SharedString> = ["general", "random", "clips"].map(Into::into).to_vec();
    let history: Vec<Rc<VecModel<SharedString>>> =
        names.iter().map(|_| Rc::new(VecModel::default())).collect();
    ui.set_messages(ModelRc::from(history[0].clone()));
    ui.set_channels(ModelRc::new(VecModel::from(names)));

    let weak = ui.as_weak();
    let h = history.clone();
    ui.on_choose(move |i| {
        if let (Some(ui), Some(m)) = (weak.upgrade(), h.get(i as usize)) {
            ui.set_current(i);
            ui.set_messages(ModelRc::from(m.clone()));
        }
    });
    let weak = ui.as_weak();
    ui.on_send(move |text| {
        if let Some(ui) = weak.upgrade() {
            let m = &history[ui.get_current() as usize];
            m.insert(m.row_count(), text);
        }
    });

    ui.window().on_close_requested(|| CloseRequestResponse::HideWindow);

    let menu = Menu::new();
    menu.append(&MenuItem::with_id("open", "Open Falcon", true, None))?;
    menu.append(&MenuItem::with_id("quit", "Quit", true, None))?;
    let _tray = TrayIconBuilder::new()
        .with_icon(tray_image())
        .with_tooltip("Falcon")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    let weak = ui.as_weak();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| match e.id.0.as_str() {
        "open" => show(weak.clone()),
        "quit" => {
            let _ = slint::quit_event_loop();
        }
        _ => {}
    }));
    let weak = ui.as_weak();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            show(weak.clone());
        }
    }));

    ui.show()?;
    slint::run_event_loop_until_quit()?;
    Ok(())
}
