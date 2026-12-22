use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetDesktopWindow, GetForegroundWindow, GetWindowThreadProcessId,
    HWND_TOPMOST, IsIconic, IsWindowVisible, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_SHOWWINDOW,
    SetWindowPos,
};
use windows::core::{BOOL, PWSTR};

const EMULATORS: [(&str, &str); 2] = [("retroarch", "RetroArch"), ("dolphin", "Dolphin")];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub name: &'static str,
    pub window: isize,
    pub area: Area,
    pub mode: &'static str,
}

fn emulator(window: HWND) -> Option<&'static str> {
    let mut id = 0;
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&buffer[..length as usize]).to_lowercase();
    let file = path.rsplit('\\').next()?;
    EMULATORS
        .iter()
        .find(|(prefix, _)| file.starts_with(prefix))
        .map(|(_, name)| *name)
}

fn client_area(window: HWND) -> Option<Area> {
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetClientRect(window, &mut rect).ok()?;
        ClientToScreen(window, &mut origin).ok().ok()?;
    }
    Some(Area {
        x: origin.x,
        y: origin.y,
        width: rect.right,
        height: rect.bottom,
    })
}

fn monitor(window: HWND) -> (RECT, RECT) {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let _ = GetMonitorInfoW(
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
            &mut info,
        );
    }
    (info.rcMonitor, info.rcWork)
}

fn mode(window: HWND, area: Area) -> &'static str {
    if unsafe { SHQueryUserNotificationState() } == Ok(QUNS_RUNNING_D3D_FULL_SCREEN) {
        return "exklusives Vollbild";
    }
    let (screen, _) = monitor(window);
    let covers = area.x <= screen.left
        && area.y <= screen.top
        && area.x + area.width >= screen.right
        && area.y + area.height >= screen.bottom;
    if covers {
        "randloses Vollbild"
    } else {
        "Fenster"
    }
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
    if unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() } {
        list.push(window);
    }
    BOOL(1)
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

pub fn find() -> Option<Game> {
    let mut windows: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&raw mut windows as isize));
    }
    let active = foreground();
    windows
        .into_iter()
        .filter_map(|window| {
            let name = emulator(window)?;
            let area = client_area(window)?;
            (area.width >= 200 && area.height >= 150).then_some((window, name, area))
        })
        .max_by_key(|(window, _, area)| {
            (
                window.0 as isize == active,
                i64::from(area.width) * i64::from(area.height),
            )
        })
        .map(|(window, name, area)| Game {
            name,
            window: window.0 as isize,
            area,
            mode: mode(window, area),
        })
}

pub fn desktop() -> Area {
    let (_, work) = monitor(unsafe { GetDesktopWindow() });
    Area {
        x: work.left,
        y: work.top,
        width: work.right - work.left,
        height: work.bottom - work.top,
    }
}

pub fn put_on_top(window: isize, area: Area) {
    unsafe {
        let _ = SetWindowPos(
            HWND(window as *mut _),
            Some(HWND_TOPMOST),
            area.x,
            area.y,
            area.width,
            area.height,
            SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
        );
    }
}
