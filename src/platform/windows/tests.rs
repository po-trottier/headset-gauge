use super::*;
use crate::{devices::profiles, transport};
use windows::Win32::UI::Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect};

fn session(id: u32, rx: Receiver) -> Session {
    Session {
        id,
        state: Headset::new(rx.profile, None),
        key: String::new(),
        rx,
        inputs: None,
        ambiguous: false,
    }
}

#[test]
fn tray_selects_live_devices_and_survives_removal() {
    let find = |id| profiles().find(|p| p.id == id).unwrap();
    let (a, first) = transport::simulated(find("hyperx.cloud-iii-s"));
    let (b, second) = transport::simulated(find("sony.inzone-h5"));
    let mut app = App {
        sessions: vec![session(101, first), session(102, second)],
        ..Default::default()
    };
    let status = Status {
        connected: true,
        battery: Some(50),
        charging: Some(false),
        muted: None,
    };
    b.send(Update::Sample(status)).unwrap();
    app.on_usb();
    assert_eq!(app.menu(1).selected, 102);
    assert!(!app.menu(1).can_sync);
    assert_eq!(app.menu(1).summary, "INZONE H5 · 50%\nAbout 14 hours left");
    a.send(Update::Sample(Status {
        muted: Some(true),
        ..status
    }))
    .unwrap();
    app.on_usb();
    assert!(!app.menu(1).can_sync);
    assert!(app.menu(1).summary.contains("Mic muted"));
    assert_eq!(app.menu(1).devices.len(), 2);
    assert!(app.menu(102).summary.starts_with("INZONE"));
    app.selection = Some(102);
    assert_eq!(app.menu(1).selected, 102);
    drop(b);
    app.sessions.retain_mut(Session::on_usb);
    assert_eq!(app.menu(1).selected, 101);
    assert_eq!(app.menu(1).devices.len(), 1);
}

#[test]
#[ignore = "requires Windows Explorer, a powered-on Cloud III S and active capture inputs"]
fn live_cloud_tray_and_microphones() -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let rx = transport::test_cloud().expect("Cloud III S receiver");
    let sizes = hid::lengths(&rx.path).expect("HID report sizes");
    println!("Receiver input/output lengths {sizes:?}");
    let mut s = session(101, rx);
    let status = s.rx.snapshot(Status::default()).expect("link reply");
    assert!(
        status.connected
            && status.battery.is_some()
            && status.charging.is_some()
            && status.muted.is_some()
    );
    // Read directly without running sync, writing settings or raising notifications.
    s.state.replace(status);
    s.inputs = Some(audio::Inputs::connect(0, s.state.profile.windows_inputs)?);
    let states = s.inputs.as_ref().unwrap().states()?;
    assert!(!states.is_empty());
    println!("Windows mute states {states:?}\n{}", s.summary(true));
    let app = App {
        sessions: vec![s],
        ..Default::default()
    };
    let view = app.menu(1);
    assert!(view.can_sync && view.summary.starts_with("Cloud III S · "));
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("Headset Gauge Test"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )?;
        let rect = tray::render(window, 1, status, &view.summary).and_then(|_| {
            Shell_NotifyIconGetRect(&NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                hWnd: window,
                uID: 1,
                ..Default::default()
            })
        });
        tray::remove(window, 1);
        DestroyWindow(window)?;
        println!("Windows registered the temporary icon at {:?}", rect?);
        drop(app);
        CoUninitialize();
    }
    Ok(())
}
