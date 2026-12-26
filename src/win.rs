//! The window: hands mouse, keys and time to [`App`], and its pictures to
//! the screen. Only plain Windows calls, declared below.

use std::cell::RefCell;
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use crate::app::{App, FRAME, Key, MIN, Part};
use crate::gfx::{BLOCK, Canvas, Rect};

type Handle = *mut c_void;

#[repr(C)]
struct WndClassExW {
    size: u32,
    style: u32,
    wnd_proc: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    cls_extra: i32,
    wnd_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
    icon_small: Handle,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Area {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct Msg {
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    at: Point,
}
#[repr(C)]
struct Paint {
    hdc: Handle,
    erase: i32,
    area: Area,
    restore: i32,
    inc: i32,
    reserved: [u8; 32],
}
#[repr(C)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image: u32,
    xppm: i32,
    yppm: i32,
    used: u32,
    important: u32,
    color: u32,
}
#[repr(C)]
struct TrackMouse {
    size: u32,
    flags: u32,
    hwnd: Handle,
    hover: u32,
}
/// WINDOWPLACEMENT, kept in the saved file as it is.
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Placement {
    length: u32,
    flags: u32,
    show: u32,
    min: Point,
    max: Point,
    normal: Area,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(class: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *mut c_void,
    ) -> Handle;
    fn DefWindowProcW(hwnd: Handle, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn DestroyWindow(hwnd: Handle) -> i32;
    fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Handle, min: u32, max: u32) -> i32;
    fn PeekMessageW(msg: *mut Msg, hwnd: Handle, min: u32, max: u32, remove: u32) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn SetTimer(hwnd: Handle, id: usize, ms: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: Handle, id: usize) -> i32;
    fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn GetWindowPlacement(hwnd: Handle, p: *mut Placement) -> i32;
    fn SetWindowPlacement(hwnd: Handle, p: *const Placement) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, ini: u32) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn LoadImageW(instance: Handle, name: *const u16, kind: u32, w: i32, h: i32, flags: u32) -> Handle;
    fn GetSystemMetrics(what: i32) -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn GetDpiForWindow(hwnd: Handle) -> u32;
    fn GetDpiForSystem() -> u32;
    fn BeginPaint(hwnd: Handle, p: *mut Paint) -> Handle;
    fn EndPaint(hwnd: Handle, p: *const Paint) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, hdc: Handle) -> i32;
    fn SetCapture(hwnd: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(t: *mut TrackMouse) -> i32;
    fn FindWindowW(class: *const u16, title: *const u16) -> Handle;
    fn SetForegroundWindow(hwnd: Handle) -> i32;
    fn IsIconic(hwnd: Handle) -> i32;
    fn IsZoomed(hwnd: Handle) -> i32;
    fn GetWindowRect(hwnd: Handle, r: *mut Area) -> i32;
    fn GetSystemMetricsForDpi(what: i32, dpi: u32) -> i32;
    fn ScreenToClient(hwnd: Handle, p: *mut Point) -> i32;
    fn PostMessageW(hwnd: Handle, msg: u32, wparam: usize, lparam: isize) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn SetDIBitsToDevice(
        hdc: Handle,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        sx: i32,
        sy: i32,
        start: u32,
        lines: u32,
        bits: *const u32,
        info: *const BitmapInfo,
        usage: u32,
    ) -> i32;
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmFlush() -> i32;
    fn DwmSetWindowAttribute(hwnd: Handle, what: u32, value: *const u32, size: u32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(per_second: *mut i64) -> i32;
    fn Sleep(ms: u32);
}

/// Takes a message or a hint away; only set while one is due.
const TICK: usize = 1;
/// Once, a moment after the last move: saves, and gives the memory of the
/// ready pictures back.
const REST: usize = 2;

struct Win {
    app: App,
    canvas: Canvas,
    file: PathBuf,
    title: &'static str,
    /// The window button that is held down.
    held: Option<Part>,
    ticking: bool,
    tracking: bool,
}

thread_local! {
    static WIN: RefCell<Option<Win>> = const { RefCell::new(None) };
}

/// `None` when Windows calls back in the middle of something.
fn with<T>(f: impl FnOnce(&mut Win) -> T) -> Option<T> {
    WIN.with(|w| w.try_borrow_mut().ok().and_then(|mut w| w.as_mut().map(f)))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// Milliseconds, exact to the last one. The simpler clocks of Windows go on
/// in steps of 16, which shows on a screen that is faster than that.
fn now() -> u64 {
    let (mut count, mut per) = (0, 0);
    unsafe {
        QueryPerformanceCounter(&mut count);
        QueryPerformanceFrequency(&mut per);
    }
    (count as i128 * 1000 / per.max(1) as i128) as u64
}

/// Draws `area` in bands, each finished before it is shown.
unsafe fn show(w: &mut Win, hdc: Handle, area: Rect) {
    let (ww, wh) = (w.app.w as i32, w.app.h as i32);
    let (l, t) = ((area.x.floor() as i32).max(0), (area.y.floor() as i32).max(0));
    let (r, b) = (((area.x + area.w).ceil() as i32).min(ww), ((area.y + area.h).ceil() as i32).min(wh));
    if l >= r || t >= b {
        return;
    }
    let rows = (BLOCK as i32 / (r - l)).max(1);
    let mut y = t;
    while y < b {
        let to = (y + rows).min(b);
        w.canvas.turn_to(ww, wh, [l, y, r, to]);
        w.app.draw(&mut w.canvas);
        let info = BitmapInfo {
            size: 40,
            width: r - l,
            height: y - to,
            planes: 1,
            bits: 32,
            compression: 0,
            image: 0,
            xppm: 0,
            yppm: 0,
            used: 0,
            important: 0,
            color: 0,
        };
        let (cols, lines) = ((r - l) as u32, (to - y) as u32);
        unsafe { SetDIBitsToDevice(hdc, l, y, cols, lines, 0, 0, 0, lines, w.canvas.px.as_ptr(), &info, 0) };
        y = to;
    }
}

/// Draws what changed, and sets the timer for what is due later.
unsafe fn after(hwnd: Handle) {
    unsafe {
        let hdc = GetDC(hwnd);
        let out = with(|w| {
            for r in w.app.take_damage() {
                show(w, hdc, r);
            }
            let title = (w.app.title() != w.title).then(|| w.app.title());
            w.title = w.app.title();
            let wait = w.app.wait().filter(|ms| *ms != FRAME);
            let was = std::mem::replace(&mut w.ticking, wait.is_some());
            (title, wait, was)
        });
        ReleaseDC(hwnd, hdc);
        let Some((title, wait, was)) = out else { return };
        match wait {
            Some(ms) => {
                SetTimer(hwnd, TICK, ms, null());
            }
            None if was => {
                KillTimer(hwnd, TICK);
            }
            None => {}
        }
        if let Some(t) = title {
            SetWindowTextW(hwnd, wide(t).as_ptr());
        }
    }
}

/// One picture for the screen: waits until it is shown the last one, so the
/// next is made as late, and with the mouse as fresh, as can be.
unsafe fn frame(hwnd: Handle) {
    unsafe {
        if DwmFlush() != 0 {
            Sleep(6);
        }
        with(|w| {
            if w.app.wait() == Some(FRAME) {
                w.app.tick(now());
            }
        });
        after(hwnd);
        SetTimer(hwnd, REST, 1500, null());
    }
}

/// Whether there is anything to draw before the next event.
fn due() -> bool {
    with(|w| w.app.wait() == Some(FRAME) || w.app.dirty()) == Some(true)
}

unsafe fn save(hwnd: Handle) {
    let mut p = Placement {
        length: size_of::<Placement>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(hwnd, &mut p) };
    let out = with(|w| {
        let mut b = w.app.save();
        let raw: [u8; size_of::<Placement>()] = unsafe { std::mem::transmute(p) };
        b.extend(raw);
        (w.file.clone(), b)
    });
    let Some((file, bytes)) = out else { return };
    if std::fs::read(&file).is_ok_and(|old| old == bytes) {
        return;
    }
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // A new file that takes the old one's place, so a crash loses nothing.
    let part = file.with_extension("part");
    if std::fs::write(&part, bytes).is_ok() {
        let _ = std::fs::rename(&part, &file);
    }
}

fn key_of(code: usize) -> Option<Key> {
    let held = |k: i32| unsafe { GetKeyState(k) } < 0;
    if held(0x12) {
        return None;
    }
    if held(0x11) {
        return (code == b'Z' as usize).then_some(Key::Undo);
    }
    Some(match code {
        0x25 => Key::Left,
        0x26 => Key::Up,
        0x27 => Key::Right,
        0x28 => Key::Down,
        0x0D => Key::Enter,
        0x20 => Key::Space,
        0x1B => Key::Esc,
        0x09 => Key::Tab,
        0x08 => Key::Undo,
        0x71 => Key::Char('N'),
        0x30..=0x39 | 0x41..=0x5A => Key::Char(code as u8 as char),
        0x61..=0x65 => Key::Char((code - 0x30) as u8 as char),
        _ => return None,
    })
}

/// How thick the edge is that sizes the window.
unsafe fn border(hwnd: Handle) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96);
        GetSystemMetricsForDpi(33, dpi) + GetSystemMetricsForDpi(92, dpi)
    }
}

/// Where a point on the screen lies on our bar.
unsafe fn part_at(hwnd: Handle, lp: isize) -> Option<Part> {
    let mut p = Point {
        x: (lp & 0xFFFF) as i16 as i32,
        y: ((lp >> 16) & 0xFFFF) as i16 as i32,
    };
    unsafe { ScreenToClient(hwnd, &mut p) };
    with(|w| w.app.part_at(p.x as f32, p.y as f32))
}

/// Windows' names for the parts, so that snapping, dragging and the menu
/// on the maximise button work as in any other window.
const NAMES: [(Part, isize); 4] = [(Part::Grip, 2), (Part::Min, 8), (Part::Max, 9), (Part::Close, 20)];

unsafe extern "system" fn proc(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    unsafe {
        match msg {
            // Destroy.
            0x0002 => {
                PostQuitMessage(0);
                0
            }
            // Size.
            0x0005 => {
                if wp != 1 {
                    let dpi = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
                    let (w, h) = ((lp & 0xFFFF) as i32, ((lp >> 16) & 0xFFFF) as i32);
                    // A window too small for the layout shrinks the layout.
                    let fits = (w as f32 / MIN.0 as f32).min(h as f32 / MIN.1 as f32).max(0.2);
                    let zoomed = wp == 2;
                    with(|win| {
                        win.app.maximised = zoomed;
                        win.app.resize(w, h, dpi.min(fits));
                    });
                    after(hwnd);
                }
                0
            }
            // Paint: something else uncovered a part.
            0x000F => {
                let mut p: Paint = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut p);
                let a = p.area;
                with(|w| {
                    show(
                        w,
                        hdc,
                        Rect::new(a.left as f32, a.top as f32, (a.right - a.left) as f32, (a.bottom - a.top) as f32),
                    )
                });
                EndPaint(hwnd, &p);
                SetTimer(hwnd, REST, 1500, null());
                0
            }
            // The frame: keep the edges, but give the title bar's room to us.
            0x0083 if wp == 1 => {
                let r = lp as *mut Area;
                let top = (*r).top;
                DefWindowProcW(hwnd, msg, wp, lp);
                // A maximised window hangs over the screen by its border.
                (*r).top = top + if IsZoomed(hwnd) != 0 { border(hwnd) } else { 0 };
                0
            }
            // What lies under the mouse.
            0x0084 => {
                let edge = DefWindowProcW(hwnd, msg, wp, lp);
                if edge != 1 {
                    return edge;
                }
                let mut r = Area::default();
                GetWindowRect(hwnd, &mut r);
                let part = part_at(hwnd, lp);
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                let button = matches!(part, Some(Part::Min | Part::Max | Part::Close));
                let grab = if button { 3 } else { border(hwnd) };
                if IsZoomed(hwnd) == 0 && y < r.top + grab {
                    return 12;
                }
                NAMES.iter().find(|(p, _)| Some(*p) == part).map_or(1, |(_, n)| *n)
            }
            // The mouse on the bar: move, away, press, let go.
            0x00A0 => {
                let part = NAMES.iter().find(|(_, n)| *n == wp as isize).map(|(p, _)| *p);
                with(|w| {
                    w.app.over_part(part);
                    w.app.mouse_leave();
                });
                let mut t = TrackMouse {
                    size: size_of::<TrackMouse>() as u32,
                    flags: 0x12,
                    hwnd,
                    hover: 0,
                };
                TrackMouseEvent(&mut t);

                DefWindowProcW(hwnd, msg, wp, lp)
            }
            0x02A2 => {
                with(|w| {
                    w.app.over_part(None);
                    w.held = None;
                });

                0
            }
            0x00A1 if matches!(wp, 8 | 9 | 20) => {
                with(|w| w.held = NAMES.iter().find(|(_, n)| *n == wp as isize).map(|(p, _)| *p));
                0
            }
            0x00A2 if matches!(wp, 8 | 9 | 20) => {
                let held = with(|w| w.held.take()).flatten();
                match (held, wp) {
                    (Some(Part::Min), 8) => {
                        ShowWindow(hwnd, 6);
                    }
                    (Some(Part::Max), 9) => {
                        ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { 9 } else { 3 });
                    }
                    (Some(Part::Close), 20) => {
                        PostMessageW(hwnd, 0x0010, 0, 0);
                    }
                    _ => {}
                }
                0
            }
            // Active or not: the frame is ours, nothing to repaint.
            0x0086 => DefWindowProcW(hwnd, msg, wp, -1),
            // Close, or Windows shuts down.
            0x0010 => {
                save(hwnd);
                DestroyWindow(hwnd);
                0
            }
            0x0016 => {
                save(hwnd);
                0
            }
            // Erase: every pixel is drawn anyway.
            0x0014 => 1,
            // Smallest size.
            0x0024 => {
                let min = (lp + 24) as *mut Point;
                *min = Point { x: 480, y: 360 };
                0
            }
            0x0100 => {
                if let Some(k) = key_of(wp) {
                    with(|w| w.app.key(k, now()));
                }
                0
            }
            // Timer.
            0x0113 => {
                if wp == TICK {
                    with(|w| w.app.tick(now()));
                    after(hwnd);
                } else {
                    KillTimer(hwnd, REST);
                    if with(|w| w.app.changed()) == Some(true) {
                        save(hwnd);
                    }
                    with(|w| w.canvas.rest());
                }
                0
            }
            // Mouse: move, left down (also twice), left up, right down.
            0x0200 => {
                let track = with(|w| {
                    w.app.over_part(None);
                    w.app.mouse_move(x, y, now());
                    !std::mem::replace(&mut w.tracking, true)
                });
                if track == Some(true) {
                    let mut t = TrackMouse {
                        size: size_of::<TrackMouse>() as u32,
                        flags: 2,
                        hwnd,
                        hover: 0,
                    };
                    TrackMouseEvent(&mut t);
                }

                0
            }
            0x0201 | 0x0203 => {
                SetCapture(hwnd);
                with(|w| w.app.mouse_down(x, y, now()));

                0
            }
            0x0202 => {
                with(|w| w.app.mouse_up(x, y, now()));
                ReleaseCapture();

                0
            }
            0x0204 | 0x0206 => {
                with(|w| w.app.right_down(x, y, now()));

                0
            }
            // Capture taken by something else, mouse gone.
            0x0215 => {
                with(|w| w.app.cancel());

                0
            }
            0x02A3 => {
                with(|w| {
                    w.tracking = false;
                    w.app.mouse_leave();
                });

                0
            }
            // Moved to a screen with another scale.
            0x02E0 => {
                let r = *(lp as *const Area);
                SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, 0x14);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

pub fn run() {
    // `plumedeck.exe FILE` keeps its games in FILE; the tests use that.
    let named = std::env::args_os().nth(1).map(PathBuf::from);
    let class = wide("PlumedeckWindow");
    unsafe {
        if named.is_none() {
            // Two windows would write over each other's games.
            let other = FindWindowW(class.as_ptr(), null());
            if !other.is_null() {
                if IsIconic(other) != 0 {
                    ShowWindow(other, 9);
                }
                SetForegroundWindow(other);
                return;
            }
        }
        let file = named.unwrap_or_else(|| {
            let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
            base.join("Plumedeck").join("games.dat")
        });
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_secs() as u32 ^ d.subsec_nanos());
        let mut app = App::new(seed);
        let saved = std::fs::read(&file).unwrap_or_default();
        let mut animate = 1;
        SystemParametersInfoW(0x1042, 0, (&raw mut animate).cast(), 0);
        app.calm = animate == 0;
        app.load(&saved);
        let placed = saved
            .last_chunk::<{ size_of::<Placement>() }>()
            .map(|b| std::mem::transmute::<[u8; size_of::<Placement>()], Placement>(*b));
        let placed = placed.filter(|p| {
            p.length == size_of::<Placement>() as u32 && p.normal.right - p.normal.left >= 200 && p.normal.bottom - p.normal.top >= 200
        });
        WIN.with(|w| {
            *w.borrow_mut() = Some(Win {
                app,
                canvas: Canvas::new(0, 0),
                file,
                title: "",
                held: None,
                ticking: false,
                tracking: false,
            })
        });

        let instance = GetModuleHandleW(null());
        let icon = |metric: i32| {
            let size = GetSystemMetrics(metric);
            LoadImageW(instance, std::ptr::dangling::<u16>(), 1, size, size, 0)
        };
        let wc = WndClassExW {
            size: size_of::<WndClassExW>() as u32,
            style: 0x0008,
            wnd_proc: proc,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: icon(11),
            cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            background: null_mut(),
            menu_name: null(),
            class_name: class.as_ptr(),
            icon_small: icon(49),
        };
        if RegisterClassExW(&wc) == 0 {
            return;
        }
        let mut work = Area::default();
        SystemParametersInfoW(0x30, 0, (&raw mut work).cast(), 0);
        let (room_w, room_h) = (work.right - work.left, work.bottom - work.top);
        let s = GetDpiForSystem().max(96) as i32;
        let (w, h) = ((1200 * s / 96).min(room_w * 9 / 10), (800 * s / 96).min(room_h * 9 / 10));
        let (x, y) = (work.left + (room_w - w) / 2, work.top + (room_h - h) / 2);
        let title = wide("Plumedeck");
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0x00CF_0000,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        DwmSetWindowAttribute(hwnd, 20, &1, 4);
        // Asks for the frame again, now that the title bar is ours.
        SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0, 0x37);
        match placed {
            Some(mut p) => {
                // Never starts minimised.
                p.show = if p.show == 3 { 3 } else { 1 };
                p.flags = 0;
                SetWindowPlacement(hwnd, &p);
            }
            None => {
                ShowWindow(hwnd, 1);
            }
        }
        let mut msg: Msg = std::mem::zeroed();
        loop {
            // Asleep until something happens, unless something moves.
            if !due() {
                if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                    return;
                }
                DispatchMessageW(&msg);
            }
            while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
                if msg.message == 0x0012 {
                    return;
                }
                DispatchMessageW(&msg);
            }
            if due() {
                frame(hwnd);
            }
        }
    }
}
