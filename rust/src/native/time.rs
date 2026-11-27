//! Local date/time via Win32 (no chrono). Offset for arbitrary dates respects the
//! system's DST rules, matching C# TimeZoneInfo.Local.GetUtcOffset(date).

use crate::datetime::Date;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// Current local date + minutes/seconds since midnight.
pub fn now_local() -> (Date, u32, u32) {
    let st = unsafe { GetLocalTime() };
    (
        Date::new(st.wYear as i32, st.wMonth as u32, st.wDay as u32),
        st.wHour as u32 * 60 + st.wMinute as u32,
        st.wSecond as u32,
    )
}
