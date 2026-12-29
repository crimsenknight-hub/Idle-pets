#![allow(unsafe_code)]

pub fn hour() -> f32 {
    local_hour() as f32
}

#[cfg(unix)]
fn local_hour() -> i32 {
    #[repr(C)]
    struct Tm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
        tm_gmtoff: i64,
        tm_zone: *const i8,
    }
    unsafe extern "C" {
        fn time(t: *mut i64) -> i64;
        fn localtime_r(time: *const i64, result: *mut Tm) -> *mut Tm;
    }
    unsafe {
        let mut now = 0_i64;
        time(&mut now);
        let mut tm = std::mem::zeroed::<Tm>();
        if localtime_r(&now, &mut tm).is_null() { 12 } else { tm.tm_hour.clamp(0, 23) }
    }
}

#[cfg(windows)]
fn local_hour() -> i32 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    unsafe {
        let mut now = std::mem::zeroed::<SYSTEMTIME>();
        GetLocalTime(&mut now);
        i32::from(now.wHour).clamp(0, 23)
    }
}
