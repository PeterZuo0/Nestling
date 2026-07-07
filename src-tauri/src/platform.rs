#[derive(Debug)]
pub struct CollectedActivity {
    pub app_name: String,
    pub process_name: String,
    pub window_title: String,
    pub is_idle: bool,
}

#[cfg(windows)]
pub fn current_activity() -> CollectedActivity {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::{CloseHandle, HWND, MAX_PATH};
    use windows::Win32::System::ProcessStatus::K32GetModuleBaseNameW;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
    };
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        let window_title = read_window_title(hwnd);
        let mut process_id = 0_u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id));
        let process_name = read_process_name(process_id).unwrap_or_else(|| "unknown.exe".to_string());
        let app_name = process_name
            .trim_end_matches(".exe")
            .trim_end_matches(".EXE")
            .to_string();

        return CollectedActivity {
            app_name,
            process_name,
            window_title,
            is_idle: idle_seconds() >= 300,
        };
    }

    unsafe fn read_window_title(hwnd: HWND) -> String {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buffer = vec![0_u16; len as usize + 1];
        let read = GetWindowTextW(hwnd, &mut buffer);
        OsString::from_wide(&buffer[..read as usize])
            .to_string_lossy()
            .trim()
            .to_string()
    }

    unsafe fn read_process_name(process_id: u32) -> Option<String> {
        if process_id == 0 {
            return None;
        }
        let handle = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
            false,
            process_id,
        )
        .ok()?;
        let mut buffer = vec![0_u16; MAX_PATH as usize];
        let len = K32GetModuleBaseNameW(handle, None, &mut buffer);
        let _ = CloseHandle(handle);
        if len == 0 {
            return None;
        }
        Some(
            OsString::from_wide(&buffer[..len as usize])
                .to_string_lossy()
                .to_string(),
        )
    }

    unsafe fn idle_seconds() -> u32 {
        let mut last_input = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut last_input).as_bool() {
            (GetTickCount() - last_input.dwTime) / 1000
        } else {
            0
        }
    }
}

#[cfg(not(windows))]
pub fn current_activity() -> CollectedActivity {
    CollectedActivity {
        app_name: "Nestling".to_string(),
        process_name: "nestling".to_string(),
        window_title: "Activity collection is implemented for Windows first".to_string(),
        is_idle: false,
    }
}
