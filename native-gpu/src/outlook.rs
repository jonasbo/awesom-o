//! Reads today's appointments from classic Outlook, if it is open. The new Outlook has no such door.
use crate::excel::{member, Apartment};
use windows::{
    core::*,
    Win32::{
        Globalization::{GetDateFormatEx, DATE_SHORTDATE},
        System::{Com::*, SystemInformation::GetLocalTime, Variant::SystemTimeToVariantTime},
        UI::WindowsAndMessaging::FindWindowW,
    },
};
const DATE: u16 = 7;
const CALENDAR: i32 = 9;
const DECLINED: i32 = 4;

/// Days since 30 December 1899, with the time as a fraction.
fn date(v: &VARIANT) -> Option<f64> {
    // A VARIANT starts with its type, and its value is at byte 8.
    let start = (v as *const VARIANT).cast::<u8>();
    unsafe { (*start.cast::<u16>() == DATE).then(|| *start.add(8).cast::<f64>()) }
}
unsafe fn get(obj: &IDispatch, key: PCWSTR) -> Result<VARIANT> {
    member(obj, key, DISPATCH_PROPERTYGET, &mut [])
}
unsafe fn read() -> Result<Vec<(u32, String)>> {
    // Without this check Windows would start Outlook.
    FindWindowW(w!("rctrl_renwnd32"), None)?;
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    let _apartment = Apartment;
    let class = CLSIDFromProgID(w!("Outlook.Application"))?;
    let app: IDispatch = CoCreateInstance(&class, None, CLSCTX_LOCAL_SERVER)?;
    let session = IDispatch::try_from(&get(&app, w!("Session"))?)?;
    let folder = member(
        &session,
        w!("GetDefaultFolder"),
        DISPATCH_METHOD,
        &mut [CALENDAR.into()],
    )?;
    let items = IDispatch::try_from(&get(&IDispatch::try_from(&folder)?, w!("Items"))?)?;
    // Outlook expands series only in a list that is sorted by start.
    member(
        &items,
        w!("Sort"),
        DISPATCH_METHOD,
        &mut [BSTR::from("[Start]").into()],
    )?;
    member(
        &items,
        w!("IncludeRecurrences"),
        DISPATCH_PROPERTYPUT,
        &mut [true.into()],
    )?;
    let time = GetLocalTime();
    let mut now = 0.;
    SystemTimeToVariantTime(&time, &mut now);
    let mut day = [0u16; 80];
    let len = GetDateFormatEx(
        None,
        DATE_SHORTDATE,
        Some(&time),
        None,
        Some(&mut day),
        None,
    );
    let day = String::from_utf16_lossy(&day[..(len as usize).saturating_sub(1)]);
    let found = member(
        &items,
        w!("Restrict"),
        DISPATCH_METHOD,
        &mut [BSTR::from(format!("[Start] >= '{day} 00:00'").as_str()).into()],
    )?;
    let found = IDispatch::try_from(&found)?;
    let mut list = vec![];
    let mut next = w!("GetFirst");
    for _ in 0..100 {
        let item = member(&found, next, DISPATCH_METHOD, &mut [])?;
        next = w!("GetNext");
        // After the last one comes Nothing.
        let Ok(item) = IDispatch::try_from(&item) else {
            break;
        };
        let Some(start) = date(&get(&item, w!("Start"))?) else {
            continue;
        };
        if start >= now.floor() + 1. {
            break;
        }
        let whole = bool::try_from(&get(&item, w!("AllDayEvent"))?)?;
        let status = i32::try_from(&get(&item, w!("MeetingStatus"))?)?;
        let answer = i32::try_from(&get(&item, w!("ResponseStatus"))?)?;
        // 5 and 7 are cancelled meetings.
        if start >= now.floor() && !whole && !matches!(status, 5 | 7) && answer != DECLINED {
            let title = BSTR::try_from(&get(&item, w!("Subject"))?)?.to_string();
            list.push((minutes(start), title))
        }
    }
    Ok(list)
}
fn minutes(date: f64) -> u32 {
    ((date - date.floor()) * 1440.).round() as u32
}
/// Minutes since midnight and title. Can take seconds, so not for the main thread.
pub fn today() -> Option<Vec<(u32, String)>> {
    unsafe { read().ok() }
}
#[cfg(test)]
mod tests {
    use super::*;
    // Every Windows has this dictionary, which takes the same kinds of calls as Outlook.
    #[test]
    fn talks_to_other_programs() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let _apartment = Apartment;
            let class = CLSIDFromProgID(w!("Scripting.Dictionary")).unwrap();
            let d: IDispatch = CoCreateInstance(&class, None, CLSCTX_ALL).unwrap();
            member(&d, w!("CompareMode"), DISPATCH_PROPERTYPUT, &mut [1.into()]).unwrap();
            // Arguments go in their normal order.
            member(
                &d,
                w!("Add"),
                DISPATCH_METHOD,
                &mut [BSTR::from("Key").into(), BSTR::from("Stand-up").into()],
            )
            .unwrap();
            let item = member(
                &d,
                w!("Item"),
                DISPATCH_PROPERTYGET,
                &mut [BSTR::from("KEY").into()],
            )
            .unwrap();
            assert_eq!(BSTR::try_from(&item).unwrap().to_string(), "Stand-up");
            assert_eq!(i32::try_from(&get(&d, w!("Count")).unwrap()).unwrap(), 1);
            assert_eq!(date(&item), None);
        }
    }
    #[test]
    fn times() {
        assert_eq!(minutes(46379. + 9.5 / 24.), 570);
    }
}
