#![windows_subsystem = "windows"]
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
            Dxgi::{Common::*, *},
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::*},
        UI::WindowsAndMessaging::*,
    },
};
type Fallible<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const H: u32 = 288;
const SAMPLE: DXGI_SAMPLE_DESC = DXGI_SAMPLE_DESC {
    Count: 1,
    Quality: 0,
};
const FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;
static MODE: AtomicUsize = AtomicUsize::new(0);

mod alerts;
mod ask;
mod audio;
mod briefing;
mod bubble;
mod companion;
mod idle;
mod manners;
mod motion;
mod outfit;
mod outlook;
mod paint;
mod place;
mod pointer;
mod reactions;
mod stats;
mod travel;
mod usage;
mod voice;
use reactions::ACTIONS;
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if pointer::handle(hwnd, msg, l) || desktop::handle(hwnd, msg, l) {
        return LRESULT(0);
    }
    match msg {
        WM_POWERBROADCAST if w.0 == 10 => {
            alerts::power_change();
            return LRESULT(1);
        }
        WM_RBUTTONUP => {
            pointer::touch();
            let mut next = (MODE.load(Ordering::Relaxed) + 1) % ACTIONS.len();
            while matches!(ACTIONS[next].0, "Wiring" | "Welding") {
                next += 1;
            }
            MODE.store(next, Ordering::Relaxed);
        }
        WM_KEYDOWN if (49..=52).contains(&w.0) => MODE.store(w.0 - 49, Ordering::Relaxed),
        WM_KEYDOWN if w.0 == 27 => {
            let _ = DestroyWindow(hwnd);
        }
        WM_MBUTTONUP => {
            let _ = DestroyWindow(hwnd);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn run(log: &mut String, bench: bool) -> Fallible<()> {
    use std::fmt::Write;
    let start = Instant::now();
    let smoke = std::env::args().any(|s| s == "--smoke");
    let test = smoke || std::env::args().any(|s| s == "--test");
    let mut stage: usize = 0;
    let mut smoke_clock = Instant::now();
    let mut smoke_home = RECT::default();
    let mut parked_frames = None;
    let mut presents = 0u64;
    let mut saw_return = false;
    let (sim, sim_rx) = std::sync::mpsc::channel();
    let rx = if smoke {
        Some(sim_rx)
    } else if bench || std::env::args().any(|s| s == "--preview") {
        None
    } else {
        match hooks::listen(test) {
            Ok(r) => Some(r),
            Err(e)
                if e.kind() == std::io::ErrorKind::PermissionDenied
                    && !std::env::args().any(|s| s == "--agents") =>
            {
                None
            }
            Err(e) => return Err(e.into()),
        }
    };
    if !test && rx.is_some() {
        if update::apply() {
            return Ok(());
        }
        update::watch();
    }
    panel::init(test, rx.is_some());
    let mut board = board::Board::default();
    let mut notices = alerts::Queue::default();
    let mut previous_notice = None;
    let mut previous_agent = None;
    let mut agent_source = String::new();
    let mut switch_at = 0u64;
    let mut badges = panel::Badge::default();
    let instance: HINSTANCE = GetModuleHandleW(None)?.into();
    let class = w!("AwesomoGpuPreview");
    let wc = WNDCLASSW {
        style: CS_DBLCLKS,
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(Error::from_win32().into());
    }
    let hwnd = CreateWindowExW(
        WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        class,
        w!("AWESOM-O 3000 GPU"),
        WS_POPUP,
        GetSystemMetrics(SM_CXSCREEN) - 460,
        GetSystemMetrics(SM_CYSCREEN) - 360,
        452,
        H as i32,
        None,
        None,
        instance,
        None,
    )?;
    if !bench {
        desktop::init(hwnd, test)?;
        desktop::configure_health(!test && rx.is_some());
    }
    let (mut dev, mut ctx) = (None, None);
    D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        HMODULE::default(),
        D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        None,
        D3D11_SDK_VERSION,
        Some(&mut dev),
        None,
        Some(&mut ctx),
    )?;
    let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
    let dx: IDXGIDevice = dev.cast()?;
    let adapter = dx.GetAdapter()?;
    let name = adapter.GetDesc()?.Description;
    writeln!(
        log,
        "{}",
        String::from_utf16_lossy(&name).trim_end_matches('\0')
    )?;
    let factory: IDXGIFactory2 = adapter.GetParent()?;
    let swap = factory.CreateSwapChainForComposition(
        &dev,
        &DXGI_SWAP_CHAIN_DESC1 {
            Width: 452,
            Height: H,
            Format: FORMAT,
            SampleDesc: SAMPLE,
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        },
        None,
    )?;
    let composition: IDCompositionDevice = DCompositionCreateDevice(&dx)?;
    let target = composition.CreateTargetForHwnd(hwnd, true)?;
    let visual = composition.CreateVisual()?;
    visual.SetContent(&swap)?;
    target.SetRoot(&visual)?;
    let mut surface_size = (0, 0);
    let mut fit_surface = || -> Fallible<()> {
        let mut client = RECT::default();
        GetClientRect(hwnd, &mut client)?;
        let size = (client.right, client.bottom);
        if size != surface_size && size.0 > 0 && size.1 > 0 {
            // The composition swap chain has no HWND and never stretches itself.
            visual.SetTransform2(&windows::Foundation::Numerics::Matrix3x2 {
                M11: size.0 as f32 / 452.,
                M22: size.1 as f32 / H as f32,
                ..Default::default()
            })?;
            composition.Commit()?;
            surface_size = size;
        }
        Ok(())
    };
    fit_surface()?;
    let back: ID3D11Texture2D = swap.GetBuffer(0)?;
    let mut renderer = Some(paint::Painter::new(&back.cast()?)?);
    let mut rig = motion::Rig::default();
    let mut journey = travel::Journey::default();
    if !test && !bench && rx.is_some() {
        usage::start();
    }
    let alive = !test && !bench;
    let mut mind = companion::Companion::new(
        hooks::utc() as u64,
        if alive && rx.is_some() {
            desktop::load_day()
        } else {
            Default::default()
        },
    );
    let mut bubble = bubble::Bubble::default();
    let mut watch = manners::Watch::default();
    let mut unseen = None;
    let mut outfit = "";
    let mut clock = None;
    let mut gauge = 0f32;
    let focus = reactions::index("Focus").unwrap();
    let mut fatigue = 0f32;
    let mut fatigue_clock = Instant::now();
    let mut idle = idle::Idle::new();
    writeln!(
        log,
        "Renderer ready {:.1} ms",
        start.elapsed().as_secs_f64() * 1000.
    )?;
    let timer = CreateWaitableTimerExW(
        None,
        None,
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
        TIMER_ALL_ACCESS.0,
    )?;
    let mut msg = MSG::default();
    let mut mode = usize::MAX;

    let mut epoch = start;
    let mut delay = 0f32;
    let mut last = None;
    let mut stamps = Vec::new();
    loop {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                return Ok(());
            }
            if !ask::dialog(&msg) && !desktop::settings::dialog(&msg) && !panel::dialog(&msg) {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if smoke
            && smoke_clock.elapsed().as_millis()
                > [
                    500, 500, 2700, 2350, 2700, 2350, 500, 500, 500, 500, 500, 1050, 1550, 1650,
                ][stage]
        {
            match stage {
                0 => {
                    pointer::smoke(hwnd)?;
                    desktop::command(hwnd, 7002)?;
                    desktop::command(hwnd, 7103)?;
                    if !desktop::accepts("Teams")
                        || desktop::accepts("Excel")
                        || !desktop::accepts("Mail")
                        || desktop::lead() != 3
                    {
                        return Err("Alert preferences failed".into());
                    }
                    for height in [100, 184, 200, 140] {
                        desktop::command(hwnd, height)?;
                        fit_surface()?;
                        composition.WaitForCommitCompletion()?;
                        let mut client = RECT::default();
                        GetClientRect(hwnd, &mut client)?;
                        if (client.right, client.bottom) != (452 * height / 184, 288 * height / 184)
                        {
                            return Err("Size mismatch".into());
                        }
                        let painter = renderer.as_ref().unwrap();
                        let id = reactions::index("Terminal").unwrap();
                        painter.draw(&motion::Rig::default().sample(
                            id,
                            1.,
                            motion::target(id, 1.),
                        ))?;
                        painter.hit_region(hwnd)?;
                        swap.Present(1, DXGI_PRESENT(0)).ok()?;
                    }
                    desktop::command(hwnd, 5)?;
                    desktop::command(hwnd, 6)?;
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r)?;
                    smoke_home = r;
                    if r.right - r.left != 452 * 140 / 184 || !desktop::quiet() {
                        return Err("Size or quiet toggle failed".into());
                    }
                }
                1 => {
                    desktop::command(hwnd, 10)?;
                    if !desktop::hidden() {
                        return Err("Hide request failed".into());
                    }
                }
                2 => {
                    if renderer.is_some()
                        || !journey.parked
                        || IsWindowVisible(hwnd).as_bool()
                        || parked_frames != Some(presents)
                    {
                        return Err("Did not park with zero additional frames".into());
                    }
                    sim.send(hooks::Event {
                        source: "Mail".into(),
                        kind: "Signal".into(),
                        activity: "Mail".into(),
                        ..Default::default()
                    })?;
                }
                3 => {
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r)?;
                    if !saw_return
                        || r.left != smoke_home.left
                        || !IsWindowVisible(hwnd).as_bool()
                        || ACTIONS[mode].0 != "Mail"
                        || desktop::hidden()
                    {
                        return Err("Restore failed".into());
                    }
                    bubble::smoke(hwnd)?;
                    ask::smoke(hwnd)?;
                    saw_return = false;
                    desktop::set_call(true);
                }
                4 => {
                    // An alert does not bring him back during a call, the end of it does.
                    if !journey.parked || IsWindowVisible(hwnd).as_bool() || !desktop::hidden() {
                        return Err("Did not step aside for a call".into());
                    }
                    desktop::wake();
                    if !desktop::hidden() {
                        return Err("Came back during a call".into());
                    }
                    desktop::set_call(false);
                }
                5 => {
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r)?;
                    if !saw_return || r.left != smoke_home.left || !IsWindowVisible(hwnd).as_bool()
                    {
                        return Err("Did not return after a call".into());
                    }
                    desktop::command(hwnd, 2)?;
                }
                6 => desktop::command(hwnd, 3)?,
                7 => desktop::command(hwnd, 4)?,
                8 => {
                    desktop::command(hwnd, 8)?;
                    health::simulate_failure();
                }
                9 => {
                    if !desktop::paused()
                        || ACTIONS[mode].0 != "Alarm"
                        || !health::report().contains("HTTP 503")
                    {
                        return Err("Health alarm failed".into());
                    }
                    excel::point_at((smoke_home.left + 120, smoke_home.top + 140));
                }
                10 => {
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r)?;
                    let scale = (smoke_home.right - smoke_home.left) as f64 / 452.;
                    if ACTIONS[mode].0 != "Pointing"
                        || r.left != smoke_home.left + 120 - (121. * scale).round() as i32
                        || r.top != smoke_home.top + 140 - (168. * scale).round() as i32
                    {
                        return Err("Cell pointing position failed".into());
                    }
                    smoke_home = r;
                    saw_return = false;
                    desktop::command(hwnd, 1000 + travel::RETURN as i32)?;
                }
                11 => {
                    if mode != travel::FETCH || journey.parked {
                        return Err("Round trip skipped the departure".into());
                    }
                    desktop::command(hwnd, 3)?;
                }
                12 => {
                    if mode != travel::RETURN || !saw_return || journey.parked {
                        return Err("Interrupted trip missed the return".into());
                    }
                }
                _ => {
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r)?;
                    if mode != 2 || r.left != smoke_home.left || r.top != smoke_home.top {
                        return Err("Interrupted trip lost destination or home".into());
                    }
                    desktop::command(hwnd, 11)?;
                    return Ok(());
                }
            }
            stage += 1;
            smoke_clock = Instant::now();
        }
        let mut wake_after = u32::MAX;
        if alive || rx.is_some() || excel::connected() || previous_notice.is_some() {
            let now = start.elapsed().as_millis() as u64;
            let mut changed = false;
            for event in rx.iter().flat_map(|r| r.try_iter()).take(256) {
                if event.kind == "Limits" {
                    if let Some(limits) = event.limits {
                        usage::set(&event.source, limits)
                    }
                    continue;
                }
                if matches!(event.kind.as_str(), "Signal" | "Calendar") {
                    notices.receive(
                        event,
                        now,
                        desktop::paused(),
                        board.top(now).is_some(),
                        desktop::accepts,
                    );
                    continue;
                }
                board.accept(event, now);
                changed = true;
            }
            let mut taste = desktop::taste();
            // Without the agents another companion runs, which does this.
            taste.briefing &= rx.is_some();
            if alive {
                // Requests from clicks and the menu come at once, all else a few times a second.
                let due = clock.is_none_or(|at| now >= at) || changed || companion::requested();
                if due {
                    clock = Some(now + 200);
                    desktop::watch_calls(&mut watch, now);
                    let moment = companion::Moment::read(now);
                    mind.agenda = notices
                        .starts(desktop::accepts)
                        .into_iter()
                        .filter_map(|t| desktop::minutes_today(hooks::unix(t)))
                        .collect();
                    outfit = desktop::outfit(&moment.date);
                    mind.tick(&moment, &taste, &mut board);
                    if rx.is_some() {
                        if let Some(day) = mind.unsaved() {
                            desktop::save_day(day)
                        }
                    }
                }
            } else {
                board.news.clear()
            }
            let top = board.top(now);
            if !test && desktop::accepts("Windows") && alerts::battery() {
                notices.receive(
                    alerts::battery_event(),
                    now,
                    desktop::paused(),
                    top.is_some(),
                    desktop::accepts,
                )
            }
            wake_after = notices.schedule(now, hooks::utc(), desktop::lead(), desktop::accepts);
            let (delay, incidents) = health::poll(now);
            wake_after = wake_after.min(delay);
            if let Some(list) = incidents {
                desktop::settings::update();
                if !list.is_empty() {
                    mind.alert("Alarm", &list.join(", "), 0, &taste, now);
                    notices.enqueue("Alarm", "Health", now);
                    if !test && desktop::alerts() {
                        desktop::notify(
                            hwnd,
                            &list.into_iter().take(3).collect::<Vec<_>>().join(", "),
                            true,
                        );
                    }
                }
            }
            excel::poll(|action| notices.excel(action, now, top.is_some() && !desktop::paused()));
            let notice = notices.tick(
                now,
                desktop::paused(),
                pointer::held(),
                top.map(|s| s.rank()),
            );
            let new_notice = notice.is_some() && notice != previous_notice;
            if new_notice {
                desktop::wake();
                if let Some(n) = notice.filter(|n| alive && n.action != "Alarm") {
                    mind.alert(n.action, "", desktop::lead(), &taste, now)
                }
            }
            let agent = top.filter(|_| !desktop::paused());
            let urgent = agent.is_some_and(|s| s.rank() >= 80);
            let show = mind.show().filter(|_| !urgent && notice.is_none());
            let active = notice.map(|n| n.action).or(show).or_else(|| {
                agent.map(|s| match s.animation(now) {
                    "Passed" if !desktop::celebrate() => "Success",
                    "Waiting" if mind.impatience() == 2 => "Knock",
                    "Waiting" if mind.impatience() == 3 => "Sign",
                    a => a,
                })
            });
            wake_after = wake_after.min(mind.wake_after(now));
            if let Some(current) = top {
                wake_after = wake_after.min(current.wake_after(now));
                if changed && !desktop::paused() {
                    desktop::wake()
                }
            }
            if changed || active != previous_agent {
                desktop::status(
                    hwnd,
                    top.map(|s| format!("{} · {}", s.source, s.detail))
                        .unwrap_or_else(|| "Agents idle".into()),
                );
            }
            let source = notice
                .map(|n| n.source)
                .or_else(|| {
                    top.filter(|_| !desktop::paused())
                        .map(|s| s.source.as_str())
                })
                .unwrap_or_default();
            let defer = notice.is_none()
                && show.is_none()
                && previous_notice.is_none()
                && top.is_some_and(|s| s.rank() < 65)
                && now < switch_at
                && source == agent_source;
            if !pointer::held() && !defer {
                if source != agent_source {
                    agent_source = source.into()
                }
                previous_notice = notice;
                if active != previous_agent || new_notice {
                    previous_agent = active;
                    switch_at = now
                        + match active {
                            Some("Typing") => 2200,
                            Some("Report" | "Deploy" | "Passed" | "Failed") => 3200,
                            Some("Debugging") => 4200,
                            _ => 740,
                        };
                    MODE.store(
                        active.and_then(reactions::index).unwrap_or(0),
                        Ordering::Relaxed,
                    );
                }
            } else if defer {
                wake_after = wake_after.min((switch_at - now) as u32)
            }
            if changed {
                panel::publish(hwnd, &board, now, true)
            }
        }
        panel::publish(hwnd, &board, start.elapsed().as_millis() as u64, false);
        if panel::visible() {
            wake_after = wake_after.min(500)
        }
        let mut requested = if desktop::hidden() {
            travel::FETCH
        } else {
            MODE.load(Ordering::Relaxed) % ACTIONS.len()
        };
        if requested == 0 && mind.focusing() {
            requested = focus
        }
        if !test && !bench && !desktop::hidden() {
            requested = idle.timeout(requested, previous_agent.is_some() && !desktop::paused())
        }
        if pointer::held() && mode < ACTIONS.len() {
            requested = mode
        }
        let Some(next) = journey.next(
            hwnd,
            requested,
            mode,
            (epoch.elapsed().as_secs_f32() - delay).max(0.),
        )?
        else {
            bubble.hide();
            renderer = None;
            let _ = MsgWaitForMultipleObjectsEx(
                None,
                if smoke {
                    parked_frames.get_or_insert(presents);
                    50
                } else {
                    wake_after
                },
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            continue;
        };
        fit_surface()?;
        desktop::veil(hwnd, &mut unseen);
        excel::position(hwnd, next)?;
        if renderer.is_none() {
            renderer = Some(paint::Painter::new(&back.cast()?)?)
        }
        let painter = renderer.as_ref().unwrap();
        let clip = &ACTIONS[next];
        pointer::travel(matches!(clip.0, "Fetch" | "Return" | "Peek"));
        if mode != next {
            if mode != usize::MAX {
                audio::play(clip.0)
            }
            delay = rig.delay(next);
            mode = next;
            epoch = Instant::now();
            last = None;
        }
        let elapsed = epoch.elapsed();
        // Words are extra: without them he still does his work.
        let words = mind
            .words()
            .filter(|_| !matches!(clip.0, "Fetch" | "Return" | "Peek"));
        let _ = bubble.update(hwnd, words, !outfit.is_empty());
        if clip.2 > 0. && elapsed.as_secs_f32() >= clip.2 + delay {
            MODE.store(0, Ordering::Relaxed);
            continue;
        }
        let fps = if elapsed.as_secs_f32() < delay {
            60
        } else if !test && !bench {
            idle.update(hwnd, mode, elapsed.as_secs_f32())
        } else if !bench && elapsed.as_millis() < 500 {
            60
        } else if mode == 0 && desktop::quiet() {
            30
        } else {
            clip.1
        };
        let tick = (elapsed.as_nanos() * fps as u128 / 1_000_000_000) as u64;
        if last != Some(tick) {
            let t = elapsed.as_secs_f32();
            let animation_time = (t - delay).max(0.);
            let mut pose = journey.sample(mode, animation_time, requested);
            if !bench && !test && mode == 0 {
                idle.apply(&mut pose, t)
            }
            let exhaustion = if usage::low() { 1. } else { 0. };
            fatigue +=
                (exhaustion - fatigue) * (1. - (-fatigue_clock.elapsed().as_secs_f32() * 2.).exp());
            fatigue_clock = Instant::now();
            if !matches!(
                clip.0,
                "Sleep" | "Wake" | "Alarm" | "Attention" | "Fetch" | "Return"
            ) {
                usage::fatigue(&mut pose, start.elapsed().as_secs_f32(), fatigue);
            }
            pointer::pose(&mut pose);
            let mut frame = rig.sample(mode, t, pose);
            frame.time = animation_time;
            journey.position(hwnd, &mut frame, requested)?;
            if !test && !bench {
                if desktop::audible() {
                    if let Some(odd) = frame.step {
                        audio::play(if odd { "StepOdd" } else { "StepEven" })
                    }
                    if frame.contact_hit {
                        audio::play("Contact")
                    }
                }
                frame.badge = badges.current(&agent_source, start.elapsed().as_millis() as u64);
                let used = usage::top().map_or(0., |l| l.1 as f32 / 100.);
                gauge += (used - gauge) * 0.06;
                frame.gauge = gauge;
                frame.lamps = board.lamps();
                frame.outfit = outfit;
            }
            painter.draw(&frame)?;
            if smoke && mode < 4 && last.is_none() && std::env::args().any(|a| a == "--capture") {
                if mode == 0 {
                    let mut weary = motion::target(0, 0.7);
                    usage::fatigue(&mut weary, 0.7, 1.);
                    painter.draw(&motion::Rig::default().sample(0, 0.7, weary))?;
                    paint::capture(painter, &dev, &ctx, &back, 400)?;
                    let mut sample_rig = motion::Rig::default();
                    sample_rig.sample(0, 0., motion::target(0, 0.));
                    for i in 0..=132 {
                        let t = i as f32 / 100.;
                        let sample = sample_rig.sample(1, t, motion::target(1, 0.));
                        if i % 11 == 0 {
                            painter.draw(&sample)?;
                            paint::capture(painter, &dev, &ctx, &back, 200 + i / 11)?;
                        }
                    }
                    for (i, name) in outfit::OUTFITS.iter().skip(2).enumerate() {
                        let mut dressed =
                            motion::Rig::default().sample(0, 1., motion::target(0, 1.));
                        dressed.outfit = name;
                        dressed.gauge = [0., 0.42, 0.8, 1.][i];
                        dressed.lamps = [
                            [false; 3],
                            [true, false, false],
                            [false, true, false],
                            [false, false, true],
                        ][i];
                        painter.draw(&dressed)?;
                        paint::capture(painter, &dev, &ctx, &back, 500 + i)?;
                    }
                    let mut random = voice::Random::new(5);
                    let mut lines: Vec<_> = [
                        voice::Topic::Waiting(true, 0),
                        voice::Topic::TestsPassed,
                        voice::Topic::Nag,
                    ]
                    .iter()
                    .map(|t| voice::line("Robot", *t, "Claude", "meritax", &mut random))
                    .collect();
                    lines.push(voice::pitch(&mut random));
                    let day = stats::Day {
                        turns: 12,
                        passed: 8,
                        failed: 3,
                        waits: 4,
                        waited_seconds: 840,
                        focus_minutes: 50,
                        ..Default::default()
                    };
                    lines.push(day.report(true));
                    let facts = briefing::Facts {
                        meetings: Some(vec![
                            (570, "Stand-up".into()),
                            (660, "Design review of the new page".into()),
                        ]),
                        pulls: Some(briefing::Pulls {
                            mine: vec![("awesom-o".into(), 2, "Speech, shows and a report".into())],
                            count: 1,
                            reviews: 2,
                        }),
                    };
                    let left = stats::Left {
                        source: "Claude".into(),
                        project: "meritax".into(),
                        state: stats::State::Asked,
                        ..Default::default()
                    };
                    lines.extend(briefing::text(&facts, &[left], true, false));
                    let lines: Vec<_> = lines.iter().map(String::as_str).collect();
                    bubble::capture(&lines)?;
                    for id in 0..idle::GESTURES.len() {
                        let mut p = motion::target(0, 1.);
                        idle::gesture(&mut p, id, if id == 6 { 2.1 } else { 1. });
                        let still = motion::Rig::default().sample(0, 1., p);
                        painter.draw(&still)?;
                        paint::capture(painter, &dev, &ctx, &back, 100 + id)?;
                    }
                    for (id, a) in ACTIONS.iter().enumerate().skip(4) {
                        if matches!(id, travel::FETCH | travel::RETURN) {
                            continue;
                        }
                        let t = match a.0 {
                            "Peek" => 0.35,
                            "Celebrating" => 0.48,
                            "Report" => 1.1,
                            "Deploy" => 1.35,
                            "Sleep" => 6.,
                            "Monitoring" => 4.5,
                            "Calculating" => 1.1,
                            "Phone" => 0.46,
                            "Mail" => 2.35,
                            "Waiting" => 6.5,
                            "Catch" => 1.55,
                            "Clap" => 1.27,
                            "Knock" => 0.42,
                            "Slip" => 1.3,
                            "Hero" | "Funeral" => 2.6,
                            _ => 1.3,
                        };
                        if a.0 == "Building" {
                            let mut rig = motion::Rig::default();
                            rig.sample(0, 0., motion::target(0, 0.));
                            for i in 0..=48 {
                                let elapsed = i as f32 / 60.;
                                let shot = rig.sample(
                                    id,
                                    elapsed,
                                    motion::target(id, (elapsed - 0.56).max(0.)),
                                );
                                if i % 12 == 0 {
                                    painter.draw(&shot)?;
                                    paint::capture(painter, &dev, &ctx, &back, 410 + i / 12)?;
                                }
                            }
                        }
                        if a.0 == "Phone" {
                            let mut rig = motion::Rig::default();
                            rig.sample(0, 0., motion::target(0, 0.));
                            for i in 0..=192 {
                                let elapsed = i as f32 / 60.;
                                let pose = motion::target(id, (elapsed - rig.delay(id)).max(0.));
                                let shot = rig.sample(id, elapsed, pose);
                                if i % 16 == 0 {
                                    painter.draw(&shot)?;
                                    paint::capture(painter, &dev, &ctx, &back, 300 + i / 16)?;
                                }
                            }
                        }
                        let still = motion::Rig::default().sample(id, t, motion::target(id, t));
                        painter.draw(&still)?;
                        paint::capture(painter, &dev, &ctx, &back, id)?;
                    }
                }
                let mut still = motion::Rig::default().sample(mode, 1., motion::target(mode, 1.));
                still.badge = match mode {
                    1 => "Codex",
                    2 => "Claude",
                    _ => "",
                };
                painter.draw(&still)?;
                paint::capture(painter, &dev, &ctx, &back, mode)?;
                painter.draw(&frame)?;
            }
            painter.hit_region(hwnd)?;
            swap.Present(1, DXGI_PRESENT(0)).ok()?;
            presents += 1;
            if mode == travel::RETURN && frame.p.drive > 0.5 {
                saw_return = true
            }
            if last.is_none() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                if mode == 0 && bench {
                    writeln!(
                        log,
                        "First show {:.1} ms",
                        start.elapsed().as_secs_f64() * 1000.
                    )?;
                }
            }
            last = Some(tick);
            if bench {
                stamps.push(epoch.elapsed().as_secs_f64());
                if elapsed >= Duration::from_secs(3) {
                    let mut times: Vec<_> =
                        stamps.windows(2).map(|p| 1000. * (p[1] - p[0])).collect();
                    times.sort_by(f64::total_cmp);
                    if !times.is_empty() {
                        writeln!(
                            log,
                            "{} {:.1} presents/s, p95 {:.2} ms",
                            clip.0,
                            times.len() as f64 / (stamps.last().unwrap() - stamps[0]),
                            times[times.len() * 95 / 100]
                        )?;
                    }
                    stamps.clear();
                    if mode == 3 {
                        return Ok(());
                    }
                    MODE.store(mode + 1, Ordering::Relaxed);
                    continue;
                }
            }
        }
        let due = Duration::from_secs_f64((tick + 1) as f64 / fps as f64);
        let wait = due.saturating_sub(epoch.elapsed()).as_nanos().div_ceil(100) as i64;
        if wait > 0 {
            SetWaitableTimer(timer, &(-wait), 0, None, None, false)?;
            let _ =
                MsgWaitForMultipleObjectsEx(Some(&[timer]), 200, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}
mod board;
mod desktop;
mod excel;
mod health;
mod hooks;
mod panel;
mod setup;
mod update;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if matches!(
        args.get(1).map(String::as_str),
        Some("emit" | "mail" | "calendar")
    ) {
        if let Err(e) = alerts::cli(&args[1..]) {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    if args.get(1).is_some_and(|s| s == "--panel-test") {
        if let Err(e) = unsafe { panel::smoke() } {
            let _ = std::fs::write("panel-error.txt", e.to_string());
            std::process::exit(1)
        }
        return;
    }
    if args.len() == 3 && matches!(args[1].as_str(), "Codex" | "Claude") {
        use std::io::Write;
        match setup::cli(&args[1], &args[2]) {
            Ok(message) => {
                let _ = writeln!(std::io::stdout(), "{message}");
            }
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "{e}");
                std::process::exit(1)
            }
        }
        return;
    }
    if args.get(1).is_some_and(|s| s == "--statusline") {
        hooks::status_line(args.iter().any(|a| a == "--test"));
        return;
    }
    if args.get(1).is_some_and(|s| s == "--hook") {
        if let Some(source) = args.get(2) {
            hooks::observe(source, args.iter().any(|a| a == "--test"));
        }
        return;
    }
    // After the commands above, which agents run often and which never install anything.
    update::begin();
    let bench = std::env::args().any(|a| a == "--benchmark");
    let mut log = String::new();
    let result = unsafe { run(&mut log, bench) };
    excel::disconnect();
    if let Err(e) = result {
        log.push_str(&e.to_string());
        if !bench && !args.iter().any(|a| a == "--smoke") {
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(log.as_str()),
                    w!("GPU preview failed"),
                    MB_ICONERROR,
                );
            }
        }
        let _ = std::fs::write("gpu-error.txt", log);
        std::process::exit(1)
    }
    if bench {
        std::fs::write("gpu-benchmark.txt", log).unwrap()
    }
}
