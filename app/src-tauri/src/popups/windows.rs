#![expect(unsafe_code)]

use std::ffi::OsString;
use std::mem::size_of;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null_mut;

use cheevo_core::emulator::Emulator;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetClientRect, GetForegroundWindow, GetWindowTextW,
    GetWindowThreadProcessId, HWND_TOPMOST, IsIconic, IsWindowVisible, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SetWindowPos,
};
use windows_sys::core::BOOL;

use super::platform::{Area, GameWindow};

const MIN_WIDTH: i32 = 200;
const MIN_HEIGHT: i32 = 150;

pub fn open_programs() -> Vec<PathBuf> {
    let mut programs: Vec<_> = visible_windows().into_iter().filter_map(program).collect();
    programs.sort();
    programs.dedup();
    programs
}

pub fn find_game() -> Option<GameWindow> {
    let active = program(unsafe { GetForegroundWindow() });
    visible_windows()
        .into_iter()
        .filter(|&window| unsafe { IsIconic(window) } == 0)
        .filter_map(|window| {
            let area = client_area(window)?;
            if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
                return None;
            }
            let program = program(window)?;
            Emulator::from_program(program.file_name()?.to_str()?)?;
            let size = i64::from(area.width) * i64::from(area.height);
            let is_active = active.as_ref() == Some(&program);
            let rank = (is_active, is_running(window), size);
            let game = GameWindow {
                program,
                area,
                is_active,
            };
            Some((rank, game))
        })
        .max_by_key(|(rank, _)| *rank)
        .map(|(_, game)| game)
}

pub fn desktop() -> Option<Area> {
    let mut info = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).ok()?,
        ..Default::default()
    };
    let found = unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(null_mut(), MONITOR_DEFAULTTOPRIMARY),
            &mut info,
        )
    };
    let RECT {
        left,
        top,
        right,
        bottom,
    } = info.rcWork;
    (found != 0).then_some(Area {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

pub fn raise(window: &tauri::WebviewWindow, area: Area) {
    let Ok(handle) = window.hwnd() else { return };
    unsafe {
        SetWindowPos(
            handle.0,
            HWND_TOPMOST,
            area.x,
            area.y,
            area.width,
            area.height,
            SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
        );
    }
}

fn visible_windows() -> Vec<HWND> {
    let mut windows: Vec<HWND> = Vec::new();
    unsafe {
        EnumWindows(Some(collect), &raw mut windows as LPARAM);
    }
    windows
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    unsafe {
        if IsWindowVisible(window) != 0 {
            (*(list as *mut Vec<HWND>)).push(window);
        }
    }
    1
}

fn client_area(window: HWND) -> Option<Area> {
    let mut size = RECT::default();
    let mut corner = POINT::default();
    let found = unsafe {
        GetClientRect(window, &mut size) != 0 && ClientToScreen(window, &mut corner) != 0
    };
    found.then_some(Area {
        x: corner.x,
        y: corner.y,
        width: size.right,
        height: size.bottom,
    })
}

// Dolphin lists "JIT64 | Vulkan | HLE" in the title of its game window only. RALibretro draws only its game with SDL.
fn is_running(window: HWND) -> bool {
    let mut title = [0u16; 256];
    let mut class = [0u16; 256];
    let (title_length, class_length) = unsafe {
        (
            GetWindowTextW(window, title.as_mut_ptr(), 256),
            GetClassNameW(window, class.as_mut_ptr(), 256),
        )
    };
    text(&title, title_length).contains(" | ") || text(&class, class_length) == "SDL_app"
}

fn text(buffer: &[u16], length: i32) -> String {
    String::from_utf16_lossy(&buffer[..usize::try_from(length).unwrap_or(0)])
}

fn program(window: HWND) -> Option<PathBuf> {
    let mut id = 0;
    let mut path = [0u16; 1024];
    let mut length = u32::try_from(path.len()).ok()?;
    let found = unsafe {
        GetWindowThreadProcessId(window, &mut id);
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return None;
        }
        let found = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(process);
        found
    };
    (found != 0).then(|| OsString::from_wide(&path[..length as usize]).into())
}
