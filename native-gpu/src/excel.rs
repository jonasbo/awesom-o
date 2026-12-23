use super::*;
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    mem::MaybeUninit,
    sync::{
        atomic::AtomicU32,
        mpsc::{sync_channel, Receiver, SyncSender},
    },
};
use windows::Win32::System::{
    Com::*,
    Ole::{GetActiveObject, DISPID_PROPERTYPUT},
};

// Excel.Application and its outgoing AppEvents dispinterface.
const EXCEL: GUID = GUID::from_u128(0x00024500_0000_0000_c000_000000000046);
const EVENTS: GUID = GUID::from_u128(0x00024413_0000_0000_c000_000000000046);
const LCID: u32 = 0x409;
type Raw = *mut c_void;
#[repr(C)]
struct Sink {
    vtbl: &'static IDispatch_Vtbl,
    refs: AtomicU32,
    tx: SyncSender<&'static str>,
    #[cfg(test)]
    mock: bool,
}
impl Sink {
    fn make() -> (IDispatch, Receiver<&'static str>) {
        let (tx, rx) = sync_channel(64);
        let sink = Box::new(Self {
            vtbl: &TABLE,
            refs: AtomicU32::new(1),
            tx,
            #[cfg(test)]
            mock: false,
        });
        (
            unsafe { IDispatch::from_raw(Box::into_raw(sink).cast()) },
            rx,
        )
    }
}
// All three interface IDs share the same IDispatch vtable. Excel owns a
// reference from Advise until Unadvise. No workbook object escapes Invoke.
unsafe extern "system" fn query(this: Raw, iid: *const GUID, out: *mut Raw) -> HRESULT {
    if out.is_null() || iid.is_null() {
        return E_POINTER;
    }
    *out = std::ptr::null_mut();
    if *iid == IUnknown::IID || *iid == IDispatch::IID || *iid == EVENTS {
        add_ref(this);
        *out = this;
        S_OK
    } else {
        E_NOINTERFACE
    }
}
unsafe extern "system" fn add_ref(this: Raw) -> u32 {
    (*this.cast::<Sink>()).refs.fetch_add(1, Ordering::Relaxed) + 1
}
unsafe extern "system" fn release(this: Raw) -> u32 {
    let ptr = this.cast::<Sink>();
    let left = (*ptr).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 {
        drop(Box::from_raw(ptr))
    }
    left
}
unsafe extern "system" fn count(_: Raw, n: *mut u32) -> HRESULT {
    if n.is_null() {
        return E_POINTER;
    }
    *n = 0;
    S_OK
}
unsafe extern "system" fn info(_: Raw, _: u32, _: u32, _: *mut Raw) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn names(
    _this: Raw,
    _: *const GUID,
    _keys: *const PCWSTR,
    _n: u32,
    _: u32,
    _out: *mut i32,
) -> HRESULT {
    #[cfg(test)]
    if (*_this.cast::<Sink>()).mock && _n == 1 {
        return tests::lookup(*_keys, _out);
    }
    DISP_E_UNKNOWNNAME
}
unsafe extern "system" fn invoke(
    this: Raw,
    id: i32,
    _: *const GUID,
    _: u32,
    _flags: DISPATCH_FLAGS,
    params: *const DISPPARAMS,
    _out: *mut MaybeUninit<VARIANT>,
    _: *mut EXCEPINFO,
    _: *mut u32,
) -> HRESULT {
    let sink = &*this.cast::<Sink>();
    #[cfg(test)]
    if sink.mock {
        return tests::value(this, id, _flags, params, _out);
    }
    let action = match id {
        1563 => "Calculating",
        1564 => "Typing",
        1567 => "Scanning",
        2911 => {
            // Automation arguments are passed in reverse order. Success is last.
            let Some(args) = params.as_ref() else {
                return DISP_E_BADPARAMCOUNT;
            };
            if args.cArgs != 2 || args.rgvarg.is_null() {
                return DISP_E_BADPARAMCOUNT;
            }
            match bool::try_from(&*args.rgvarg) {
                Ok(true) => "Success",
                Ok(false) => "Error",
                Err(_) => return DISP_E_TYPEMISMATCH,
            }
        }
        _ => return S_OK,
    };
    let _ = sink.tx.try_send(action);
    S_OK
}
static TABLE: IDispatch_Vtbl = IDispatch_Vtbl {
    base__: IUnknown_Vtbl {
        QueryInterface: query,
        AddRef: add_ref,
        Release: release,
    },
    GetTypeInfoCount: count,
    GetTypeInfo: info,
    GetIDsOfNames: names,
    Invoke: invoke,
};

/// Calls a method or property by name.
pub unsafe fn member(
    obj: &IDispatch,
    key: PCWSTR,
    flags: DISPATCH_FLAGS,
    args: &mut [VARIANT],
) -> windows::core::Result<VARIANT> {
    let mut id = 0;
    obj.GetIDsOfNames(&GUID::zeroed(), &key, 1, LCID, &mut id)?;
    args.reverse();
    let mut params = DISPPARAMS {
        cArgs: args.len() as u32,
        rgvarg: args.as_mut_ptr(),
        ..Default::default()
    };
    // A new value for a property has a name of its own.
    let mut put = DISPID_PROPERTYPUT;
    if flags == DISPATCH_PROPERTYPUT {
        params.cNamedArgs = 1;
        params.rgdispidNamedArgs = &mut put;
    }
    let mut result = VARIANT::default();
    obj.Invoke(
        id,
        &GUID::zeroed(),
        LCID,
        flags,
        &params,
        Some(&mut result),
        None,
        None,
    )?;
    Ok(result)
}
unsafe fn call(obj: &IDispatch, key: PCWSTR, arg: Option<i32>) -> windows::core::Result<VARIANT> {
    match arg {
        Some(n) => member(obj, key, DISPATCH_METHOD, &mut [n.into()]),
        None => member(obj, key, DISPATCH_PROPERTYGET, &mut []),
    }
}
unsafe fn cell_edge(app: &IDispatch) -> windows::core::Result<(i32, i32)> {
    let cell = IDispatch::try_from(&call(app, w!("ActiveCell"), None)?)?;
    let window = IDispatch::try_from(&call(app, w!("ActiveWindow"), None)?)?;
    let pane = IDispatch::try_from(&call(&window, w!("ActivePane"), None)?)?;
    let points = |key| f64::try_from(&call(&cell, key, None)?);
    let screen = |key, n: f64| i32::try_from(&call(&pane, key, Some(n.round_ties_even() as i32))?);
    Ok((
        screen(
            w!("PointsToScreenPixelsX"),
            points(w!("Left"))? + points(w!("Width"))?,
        )?,
        screen(
            w!("PointsToScreenPixelsY"),
            points(w!("Top"))? + points(w!("Height"))? / 2.,
        )?,
    ))
}

pub struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
struct Connection {
    app: IDispatch,
    point: IConnectionPoint,
    cookie: u32,
    rx: Receiver<&'static str>,
    _apartment: Apartment,
}
impl Drop for Connection {
    fn drop(&mut self) {
        unsafe {
            let _ = self.point.Unadvise(self.cookie);
        }
    }
}
unsafe fn connect() -> Fallible<Connection> {
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    let apartment = Apartment;
    let mut app = None;
    GetActiveObject(&EXCEL, None, &mut app)?;
    let app = app.ok_or("Excel unavailable")?.cast::<IDispatch>()?;
    let point = app
        .cast::<IConnectionPointContainer>()?
        .FindConnectionPoint(&EVENTS)?;
    let (sink, rx) = Sink::make();
    let cookie = point.Advise(&sink)?;
    Ok(Connection {
        app,
        point,
        cookie,
        rx,
        _apartment: apartment,
    })
}
thread_local! {
 static CONNECTION:RefCell<Option<Connection>>=const{RefCell::new(None)};
 static EDGE:Cell<Option<(i32,i32)>>=const{Cell::new(None)};
}
pub fn connected() -> bool {
    CONNECTION.with_borrow(Option::is_some)
}
pub fn disconnect() {
    let old = CONNECTION.take();
    drop(old);
    EDGE.set(None)
}
pub fn poll(mut callback: impl FnMut(&'static str)) {
    CONNECTION.with_borrow(|c| {
        if let Some(c) = c {
            for s in c.rx.try_iter().take(64) {
                callback(s)
            }
        }
    })
}
pub unsafe fn command(hwnd: HWND, point: bool) {
    if connected() && !point {
        disconnect();
        return;
    }
    if !connected() {
        match connect() {
            Ok(c) => {
                CONNECTION.replace(Some(c));
                desktop::wake();
                MODE.store(reactions::index("Salute").unwrap(), Ordering::Relaxed);
            }
            Err(_) => {
                MessageBoxW(
                    hwnd,
                    w!("Open a workbook in desktop Excel, then try connecting again."),
                    w!("AWESOM-O 3000"),
                    MB_ICONINFORMATION,
                );
                return;
            }
        }
    }
    if point {
        let app = CONNECTION.with_borrow(|c| c.as_ref().map(|c| c.app.clone()));
        match app.and_then(|app| cell_edge(&app).ok()) {
            Some(edge) => {
                point_at(edge);
            }
            None => {
                MessageBoxW(
                    hwnd,
                    w!("Select a visible worksheet cell in the connected Excel window."),
                    w!("AWESOM-O 3000"),
                    MB_ICONINFORMATION,
                );
            }
        }
    }
}
pub fn point_at(edge: (i32, i32)) {
    EDGE.set(Some(edge));
    desktop::wake();
    MODE.store(reactions::index("Pointing").unwrap(), Ordering::Relaxed);
}
// At the default scale the robot origin is (226,264) and its home is
// (105,96) pixels beyond the midpoint of the right cell edge.
pub unsafe fn position(hwnd: HWND, next: usize) -> Fallible<()> {
    if ACTIONS[next].0 == "Return" {
        return Ok(());
    }
    if let Some((x, y)) = EDGE.take() {
        if ACTIONS[next].0 == "Pointing" {
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r)?;
            let scale = (r.right - r.left) as f64 / 452.;
            let left = x.saturating_sub((121. * scale).round() as i32);
            let top = y.saturating_sub((168. * scale).round() as i32);
            SetWindowPos(
                hwnd,
                None,
                left,
                top,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
            )?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const KEYS: [&str; 9] = [
        "ActiveCell",
        "ActiveWindow",
        "ActivePane",
        "Left",
        "Width",
        "Top",
        "Height",
        "PointsToScreenPixelsX",
        "PointsToScreenPixelsY",
    ];
    pub(super) unsafe fn lookup(name: PCWSTR, out: *mut i32) -> HRESULT {
        let Ok(name) = name.to_string() else {
            return DISP_E_UNKNOWNNAME;
        };
        let Some(i) = KEYS.iter().position(|k| *k == name) else {
            return DISP_E_UNKNOWNNAME;
        };
        *out = i as i32;
        S_OK
    }
    pub(super) unsafe fn value(
        this: Raw,
        id: i32,
        flags: DISPATCH_FLAGS,
        params: *const DISPPARAMS,
        out: *mut MaybeUninit<VARIANT>,
    ) -> HRESULT {
        if out.is_null() || params.is_null() {
            return E_POINTER;
        }
        let args = &*params;
        if (id < 7 && flags != DISPATCH_PROPERTYGET) || (id >= 7 && flags != DISPATCH_METHOD) {
            return DISP_E_MEMBERNOTFOUND;
        }
        let v = match id {
            0..=2 => {
                add_ref(this);
                VARIANT::from(IDispatch::from_raw(this))
            }
            3 => VARIANT::from(20.5),
            4 => VARIANT::from(80.),
            5 => VARIANT::from(30.5),
            6 => VARIANT::from(18.),
            7 | 8 if args.cArgs == 1 && !args.rgvarg.is_null() => {
                let Ok(n) = i32::try_from(&*args.rgvarg) else {
                    return DISP_E_TYPEMISMATCH;
                };
                VARIANT::from(if id == 7 { n * 2 - 1920 } else { n * 3 + 80 })
            }
            _ => return DISP_E_MEMBERNOTFOUND,
        };
        (*out).write(v);
        S_OK
    }
    #[test]
    fn active_pane_geometry() {
        unsafe {
            let (app, rx) = Sink::make();
            (*app.as_raw().cast::<Sink>()).mock = true;
            assert_eq!(cell_edge(&app).unwrap(), (-1720, 200));
            drop(app);
            assert!(matches!(
                rx.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Disconnected)
            ));
        }
    }
    #[test]
    fn automation_callbacks() {
        unsafe {
            let (sink, rx) = Sink::make();
            let mut raw = std::ptr::null_mut();
            query(sink.as_raw(), &EVENTS, &mut raw).ok().unwrap();
            let events = IDispatch::from_raw(raw);
            drop(sink);
            for (id, success, name) in [
                (1563, false, "Calculating"),
                (1564, false, "Typing"),
                (1567, false, "Scanning"),
                (2911, true, "Success"),
                (2911, false, "Error"),
            ] {
                let mut args = [VARIANT::from(success), VARIANT::default()];
                let p = DISPPARAMS {
                    cArgs: 2,
                    rgvarg: args.as_mut_ptr(),
                    ..Default::default()
                };
                events
                    .Invoke(
                        id,
                        &GUID::zeroed(),
                        LCID,
                        DISPATCH_METHOD,
                        &p,
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                assert_eq!(rx.try_recv().unwrap(), name);
            }
            assert!(events
                .Invoke(
                    2911,
                    &GUID::zeroed(),
                    LCID,
                    DISPATCH_METHOD,
                    &DISPPARAMS::default(),
                    None,
                    None,
                    None
                )
                .is_err());
            events
                .Invoke(
                    1,
                    &GUID::zeroed(),
                    LCID,
                    DISPATCH_METHOD,
                    &DISPPARAMS::default(),
                    None,
                    None,
                    None,
                )
                .unwrap();
            assert!(rx.try_recv().is_err());
            drop(events);
            assert!(matches!(
                rx.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Disconnected)
            ));
        }
    }
    #[test]
    fn agent_priority_and_calculation_delay() {
        let mut q = alerts::Queue::default();
        q.excel("Typing", 0, true);
        assert!(q.tick(1, false, false, Some(50)).is_none());
        q.excel("Typing", 10, false);
        q.excel("Calculating", 30, false);
        assert_eq!(q.tick(31, false, false, None).unwrap().action, "Typing");
        assert!(q.tick(3010, false, false, None).is_none());
        q.excel("Calculating", 3020, false);
        assert_eq!(
            q.tick(3030, true, false, Some(80)).unwrap().action,
            "Calculating"
        );
        assert!(q.tick(3040, false, false, Some(80)).is_none());
    }
}
