#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::cell::RefCell;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

// ===================== Embedded Assets =====================
#[cfg(not(feature = "small"))]
const SCHEME_NAME: &str = "摺耳貓 (高解析度)";
#[cfg(feature = "small")]
const SCHEME_NAME: &str = "摺耳貓 小頭版 (高解析度)";

#[cfg(not(feature = "small"))]
const SUBDIR_NAME: &str = "FoldCatHiRes";
#[cfg(feature = "small")]
const SUBDIR_NAME: &str = "FoldCatHiRes_Small";

#[cfg(not(feature = "small"))]
const EXTRACT_DIR_NAME: &str = "FoldCat_HiRes_Cursors";
#[cfg(feature = "small")]
const EXTRACT_DIR_NAME: &str = "FoldCat_HiRes_Cursors_Small";

#[cfg(not(feature = "small"))]
const APP_TITLE: &str = "摺耳貓 高解析度動態滑鼠游標";
#[cfg(feature = "small")]
const APP_TITLE: &str = "摺耳貓 小頭版 高解析度動態滑鼠游標";

// Order strictly matches Windows HKCU\Control Panel\Cursors\Schemes
#[cfg(not(feature = "small"))]
const CURSORS: &[(&str, &str, &[u8])] = &[
    ("Arrow",       "Arrow.ani",       include_bytes!("../../FoldCat_HiRes_Cursors/Arrow.ani")),
    ("Help",        "Help.ani",        include_bytes!("../../FoldCat_HiRes_Cursors/Help.ani")),
    ("AppStarting", "AppStarting.ani", include_bytes!("../../FoldCat_HiRes_Cursors/AppStarting.ani")),
    ("Wait",        "Wait.ani",        include_bytes!("../../FoldCat_HiRes_Cursors/Wait.ani")),
    ("Crosshair",   "Cross.ani",       include_bytes!("../../FoldCat_HiRes_Cursors/Cross.ani")),
    ("IBeam",       "IBeam.ani",       include_bytes!("../../FoldCat_HiRes_Cursors/IBeam.ani")),
    ("NWPen",       "Handwriting.ani", include_bytes!("../../FoldCat_HiRes_Cursors/Handwriting.ani")),
    ("No",          "NO.ani",          include_bytes!("../../FoldCat_HiRes_Cursors/NO.ani")),
    ("SizeNS",      "SizeNS.ani",      include_bytes!("../../FoldCat_HiRes_Cursors/SizeNS.ani")),
    ("SizeWE",      "SizeWE.ani",      include_bytes!("../../FoldCat_HiRes_Cursors/SizeWE.ani")),
    ("SizeNWSE",    "SizeNWSE.ani",    include_bytes!("../../FoldCat_HiRes_Cursors/SizeNWSE.ani")),
    ("SizeNESW",    "SizeNESW.ani",    include_bytes!("../../FoldCat_HiRes_Cursors/SizeNESW.ani")),
    ("SizeAll",     "SizeAll.ani",     include_bytes!("../../FoldCat_HiRes_Cursors/SizeAll.ani")),
    ("UpArrow",     "UpArrow.ani",     include_bytes!("../../FoldCat_HiRes_Cursors/UpArrow.ani")),
    ("Hand",        "Hand.ani",        include_bytes!("../../FoldCat_HiRes_Cursors/Hand.ani")),
];

#[cfg(feature = "small")]
const CURSORS: &[(&str, &str, &[u8])] = &[
    ("Arrow",       "Arrow.ani",       include_bytes!("../../FoldCat_HiRes_Cursors_Small/Arrow.ani")),
    ("Help",        "Help.ani",        include_bytes!("../../FoldCat_HiRes_Cursors_Small/Help.ani")),
    ("AppStarting", "AppStarting.ani", include_bytes!("../../FoldCat_HiRes_Cursors_Small/AppStarting.ani")),
    ("Wait",        "Wait.ani",        include_bytes!("../../FoldCat_HiRes_Cursors_Small/Wait.ani")),
    ("Crosshair",   "Cross.ani",       include_bytes!("../../FoldCat_HiRes_Cursors_Small/Cross.ani")),
    ("IBeam",       "IBeam.ani",       include_bytes!("../../FoldCat_HiRes_Cursors_Small/IBeam.ani")),
    ("NWPen",       "Handwriting.ani", include_bytes!("../../FoldCat_HiRes_Cursors_Small/Handwriting.ani")),
    ("No",          "NO.ani",          include_bytes!("../../FoldCat_HiRes_Cursors_Small/NO.ani")),
    ("SizeNS",      "SizeNS.ani",      include_bytes!("../../FoldCat_HiRes_Cursors_Small/SizeNS.ani")),
    ("SizeWE",      "SizeWE.ani",      include_bytes!("../../FoldCat_HiRes_Cursors_Small/SizeWE.ani")),
    ("SizeNWSE",    "SizeNWSE.ani",    include_bytes!("../../FoldCat_HiRes_Cursors_Small/SizeNWSE.ani")),
    ("SizeNESW",    "SizeNESW.ani",    include_bytes!("../../FoldCat_HiRes_Cursors_Small/SizeNESW.ani")),
    ("SizeAll",     "SizeAll.ani",     include_bytes!("../../FoldCat_HiRes_Cursors_Small/SizeAll.ani")),
    ("UpArrow",     "UpArrow.ani",     include_bytes!("../../FoldCat_HiRes_Cursors_Small/UpArrow.ani")),
    ("Hand",        "Hand.ani",        include_bytes!("../../FoldCat_HiRes_Cursors_Small/Hand.ani")),
];

#[cfg(not(feature = "small"))]
const PREVIEW_GRID_BMP: &[u8] = include_bytes!("../assets/preview_grid.bmp");
#[cfg(feature = "small")]
const PREVIEW_GRID_BMP: &[u8] = include_bytes!("../assets_small/preview_grid.bmp");

#[cfg(not(feature = "small"))]
const ARROW_ANIM_88: &[u8] = include_bytes!("../assets/arrow_anim_88.bin");
#[cfg(feature = "small")]
const ARROW_ANIM_88: &[u8] = include_bytes!("../assets_small/arrow_anim_88.bin");
const ANIM_SIZE: i32 = 88;
const ANIM_FRAME_BYTES: usize = (ANIM_SIZE as usize) * (ANIM_SIZE as usize) * 4;
const ANIM_DELAYS_MS: [u32; 12] = [1200, 67, 67, 67, 83, 117, 83, 67, 67, 67, 67, 250]; // matches Arrow.ani 12-frame smooth cycle

// ===================== Minimal Win32 FFI =====================
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HFONT = *mut c_void;
type HDC = *mut c_void;
type HKEY = *mut c_void;
type HGDIOBJ = *mut c_void;
type HMENU = *mut c_void;
type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: Option<WNDPROC>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: HICON,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: usize,
    lParam: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: i32,
    rcPaint: RECT,
    fRestore: i32,
    fIncUpdate: i32,
    rgbReserved: [u8; 32],
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [u32; 1],
}

#[repr(C)]
struct BROWSEINFOW {
    hwndOwner: HWND,
    pidlRoot: *const c_void,
    pszDisplayName: *mut u16,
    lpszTitle: *const u16,
    ulFlags: u32,
    lpfn: *const c_void,
    lParam: isize,
    iImage: i32,
}

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const BS_DEFPUSHBUTTON: u32 = 0x0001;
const BS_PUSHBUTTON: u32 = 0x0000;
const SS_LEFT: u32 = 0x0000;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_SETFONT: u32 = 0x0030;

const SW_SHOW: i32 = 5;
const IDC_ARROW: usize = 32512;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONINFORMATION: u32 = 0x0000_0040;
const MB_ICONERROR: u32 = 0x0000_0010;
const MB_ICONWARNING: u32 = 0x0000_0030;
const MB_YESNO: u32 = 0x0000_0004;
const IDYES: i32 = 6;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const TRANSPARENT: i32 = 1;
const HALFTONE: i32 = 4;
const DIB_RGB_COLORS: u32 = 0;
const SRCCOPY: u32 = 0x00CC_0020;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
const KEY_READ: u32 = 0x0002_0019;
const KEY_WRITE: u32 = 0x0002_0006;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_DWORD: u32 = 4;
const ERROR_SUCCESS: i32 = 0;

const SPI_SETCURSORS: u32 = 0x0057;
const SPIF_UPDATEINIFILE: u32 = 0x01;
const SPIF_SENDCHANGE: u32 = 0x02;

const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
const BIF_NEWDIALOGSTYLE: u32 = 0x0040;
const COINIT_APARTMENTTHREADED: u32 = 0x2;

const FW_NORMAL: i32 = 400;
const FW_SEMIBOLD: i32 = 600;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: u32 = 1;
const CLEARTYPE_QUALITY: u32 = 5;

const TIMER_ANIM_ID: usize = 1;

const ID_BTN_INSTALL: usize = 101;
const ID_BTN_RESTORE: usize = 102;
const ID_BTN_EXTRACT: usize = 103;
const ID_BTN_SETTINGS: usize = 104;
const ID_BTN_UNINSTALL: usize = 105;
const ID_LBL_STATUS: usize = 201;

const BG_COLOR: u32 = 0x00F8_F4_F2; // RGB(242, 244, 248) in COLORREF (BGR)
const TEXT_DARK: u32 = 0x0033_27_1E; // RGB(30, 39, 51)
const TEXT_MUTED: u32 = 0x0072_62_55; // RGB(85, 98, 114)

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> isize;
    fn PostQuitMessage(nExitCode: i32);
    fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> i32;
    fn UpdateWindow(hWnd: HWND) -> i32;
    fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> i32;
    fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: i32) -> i32;
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    fn SendMessageW(hWnd: HWND, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> i32;
    fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
    fn AdjustWindowRectEx(lpRect: *mut RECT, dwStyle: u32, bMenu: i32, dwExStyle: u32) -> i32;
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn GetDC(hWnd: HWND) -> HDC;
    fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *const c_void) -> usize;
    fn KillTimer(hWnd: HWND, uIDEvent: usize) -> i32;
    fn SystemParametersInfoW(uiAction: u32, uiParam: u32, pvParam: *mut c_void, fWinIni: u32) -> i32;
    fn GetDpiForWindow(hwnd: HWND) -> u32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn DeleteObject(ho: HGDIOBJ) -> i32;
    fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> HFONT;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    fn SetBrushOrgEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> i32;
    fn StretchDIBits(
        hdc: HDC,
        xDest: i32,
        yDest: i32,
        DestWidth: i32,
        DestHeight: i32,
        xSrc: i32,
        ySrc: i32,
        SrcWidth: i32,
        SrcHeight: i32,
        lpBits: *const c_void,
        lpbmi: *const BITMAPINFO,
        iUsage: u32,
        rop: u32,
    ) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *const u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        ulOptions: u32,
        samDesired: u32,
        phkResult: *mut HKEY,
    ) -> i32;
    fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;
    fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
    fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    fn RegCloseKey(hKey: HKEY) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: *mut u16) -> i32;
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(pv: *mut c_void);
}

// ===================== Helpers =====================
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn install_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "找不到 LOCALAPPDATA 環境變數。".to_string())?;
    Ok(PathBuf::from(base).join("Cursors").join(SUBDIR_NAME))
}

fn extract_to_dir(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("無法建立資料夾 {}：{}", dir.display(), e))?;
    for (_, fname, bytes) in CURSORS {
        let p = dir.join(fname);
        fs::write(&p, bytes).map_err(|e| format!("無法寫入 {}：{}", p.display(), e))?;
    }
    Ok(())
}

fn reg_set_string(key: HKEY, name: Option<&str>, value: &str, expand: bool) -> Result<(), String> {
    let wname = name.map(to_wide);
    let wval = to_wide(value);
    let typ = if expand { REG_EXPAND_SZ } else { REG_SZ };
    let rc = unsafe {
        RegSetValueExW(
            key,
            wname.as_ref().map_or(null(), |v| v.as_ptr()),
            0,
            typ,
            wval.as_ptr() as *const u8,
            (wval.len() * 2) as u32,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("寫入登錄檔失敗（錯誤碼 {}）", rc));
    }
    Ok(())
}

fn reg_set_dword(key: HKEY, name: &str, value: u32) -> Result<(), String> {
    let wname = to_wide(name);
    let rc = unsafe {
        RegSetValueExW(
            key,
            wname.as_ptr(),
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            4,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("寫入登錄檔數值失敗（錯誤碼 {}）", rc));
    }
    Ok(())
}

fn refresh_cursors() {
    unsafe {
        SystemParametersInfoW(
            SPI_SETCURSORS,
            0,
            null_mut(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
}

fn install_and_apply() -> Result<PathBuf, String> {
    let dir = install_dir()?;
    extract_to_dir(&dir)?;

    let mut h_cur: HKEY = null_mut();
    let sub_cur = to_wide(r"Control Panel\Cursors");
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_cur.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut h_cur,
            null_mut(),
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("開啟登錄檔 Control Panel\\Cursors 失敗（{}）", rc));
    }

    let mut scheme_paths = Vec::with_capacity(CURSORS.len());
    let mut res = Ok(());
    for (reg_name, fname, _) in CURSORS {
        let full = dir.join(fname);
        let full_str = full.to_string_lossy().into_owned();
        if let Err(e) = reg_set_string(h_cur, Some(reg_name), &full_str, true) {
            res = Err(e);
            break;
        }
        scheme_paths.push(full_str);
    }
    if res.is_ok() {
        res = reg_set_string(h_cur, None, SCHEME_NAME, false);
    }
    if res.is_ok() {
        res = reg_set_dword(h_cur, "Scheme Source", 1);
    }
    unsafe { RegCloseKey(h_cur) };
    res?;

    let mut h_sch: HKEY = null_mut();
    let sub_sch = to_wide(r"Control Panel\Cursors\Schemes");
    let rc2 = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_sch.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut h_sch,
            null_mut(),
        )
    };
    if rc2 == ERROR_SUCCESS {
        let joined = scheme_paths.join(",");
        let _ = reg_set_string(h_sch, Some(SCHEME_NAME), &joined, false);
        unsafe { RegCloseKey(h_sch) };
    }

    refresh_cursors();
    Ok(dir)
}

fn restore_defaults() -> Result<(), String> {
    let mut h_cur: HKEY = null_mut();
    let sub_cur = to_wide(r"Control Panel\Cursors");
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_cur.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut h_cur,
            null_mut(),
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("開啟登錄檔 Control Panel\\Cursors 失敗（{}）", rc));
    }

    let mut res = Ok(());
    for (reg_name, _, _) in CURSORS {
        if let Err(e) = reg_set_string(h_cur, Some(reg_name), "", true) {
            res = Err(e);
            break;
        }
    }
    if res.is_ok() {
        res = reg_set_string(h_cur, None, "Windows 預設", false);
    }
    if res.is_ok() {
        res = reg_set_dword(h_cur, "Scheme Source", 2);
    }
    unsafe { RegCloseKey(h_cur) };
    res?;

    refresh_cursors();
    Ok(())
}

fn uninstall_all() -> Result<(), String> {
    restore_defaults()?;
    let mut h_sch: HKEY = null_mut();
    let sub_sch = to_wide(r"Control Panel\Cursors\Schemes");
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub_sch.as_ptr(), 0, KEY_WRITE, &mut h_sch) }
        == ERROR_SUCCESS
    {
        let wname = to_wide(SCHEME_NAME);
        unsafe {
            RegDeleteValueW(h_sch, wname.as_ptr());
            RegCloseKey(h_sch);
        }
    }
    if let Ok(dir) = install_dir() {
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .map_err(|e| format!("已還原預設游標，但刪除資料夾失敗：{}", e))?;
        }
    }
    Ok(())
}

fn detect_current_scheme() -> String {
    let mut h_cur: HKEY = null_mut();
    let sub_cur = to_wide(r"Control Panel\Cursors");
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub_cur.as_ptr(), 0, KEY_READ, &mut h_cur) }
        != ERROR_SUCCESS
    {
        return "目前狀態：準備就緒（免系統管理員權限）".to_string();
    }
    let mut buf = [0u16; 256];
    let mut size: u32 = (buf.len() * 2) as u32;
    let mut typ: u32 = 0;
    let rc = unsafe {
        RegQueryValueExW(
            h_cur,
            null(),
            null_mut(),
            &mut typ,
            buf.as_mut_ptr() as *mut u8,
            &mut size,
        )
    };
    unsafe { RegCloseKey(h_cur) };
    if rc == ERROR_SUCCESS && (typ == REG_SZ || typ == REG_EXPAND_SZ) {
        let len = (size as usize / 2).min(buf.len());
        let s = String::from_utf16_lossy(&buf[..len])
            .trim_end_matches('\0')
            .to_string();
        if s == SCHEME_NAME {
            return format!("目前狀態：已套用「{}」游標", SCHEME_NAME);
        }
        if !s.is_empty() {
            return format!("目前配置：{}（點下方按鈕即可切換為摺耳貓）", s);
        }
    }
    "目前狀態：Windows 預設游標（免系統管理員權限）".to_string()
}

fn pick_folder(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let hr = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let mut display = [0u16; 260];
        let title = to_wide("請選擇要解壓縮 15 個動態游標 (.ani) 的資料夾");
        let mut bi = BROWSEINFOW {
            hwndOwner: hwnd,
            pidlRoot: null(),
            pszDisplayName: display.as_mut_ptr(),
            lpszTitle: title.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            lpfn: null(),
            lParam: 0,
            iImage: 0,
        };
        let pidl = SHBrowseForFolderW(&mut bi);
        let result = if !pidl.is_null() {
            let mut path_buf = [0u16; 260];
            if SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0 {
                let end = path_buf.iter().position(|&c| c == 0).unwrap_or(path_buf.len());
                Some(PathBuf::from(String::from_utf16_lossy(&path_buf[..end])))
            } else {
                None
            }
        } else {
            None
        };
        if !pidl.is_null() {
            CoTaskMemFree(pidl);
        }
        if hr >= 0 {
            CoUninitialize();
        }
        result
    }
}

fn msgbox(hwnd: HWND, text: &str, flags: u32) -> i32 {
    let wt = to_wide(text);
    let wc = to_wide(APP_TITLE);
    unsafe { MessageBoxW(hwnd, wt.as_ptr(), wc.as_ptr(), flags) }
}

// ===================== App State =====================
struct AppState {
    bg_brush: HBRUSH,
    font_title: HFONT,
    font_body: HFONT,
    font_btn: HFONT,
    dpi: i32,
    anim_frame: usize,
}

thread_local! {
    static G_STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn scale(v: i32, dpi: i32) -> i32 {
    (v * dpi + 48) / 96
}

fn paint_preview_grid(hdc: HDC, x: i32, y: i32, dw: i32, dh: i32) {
    if PREVIEW_GRID_BMP.len() < 54 {
        return;
    }
    let px_off = u32::from_le_bytes(PREVIEW_GRID_BMP[10..14].try_into().unwrap()) as usize;
    let bmp_w = i32::from_le_bytes(PREVIEW_GRID_BMP[18..22].try_into().unwrap());
    let bmp_h = i32::from_le_bytes(PREVIEW_GRID_BMP[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(PREVIEW_GRID_BMP[28..30].try_into().unwrap());
    if px_off >= PREVIEW_GRID_BMP.len() || bmp_w <= 0 || bmp_h == 0 {
        return;
    }
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bmp_w,
            biHeight: bmp_h,
            biPlanes: 1,
            biBitCount: bpp,
            biCompression: 0,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [0],
    };
    unsafe {
        SetStretchBltMode(hdc, HALFTONE);
        SetBrushOrgEx(hdc, 0, 0, null_mut());
        StretchDIBits(
            hdc,
            x,
            y,
            dw,
            dh,
            0,
            0,
            bmp_w,
            bmp_h.abs(),
            PREVIEW_GRID_BMP[px_off..].as_ptr() as *const c_void,
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

fn paint_anim_frame(hdc: HDC, x: i32, y: i32, dw: i32, dh: i32, frame_idx: usize) {
    let idx = frame_idx % ANIM_DELAYS_MS.len();
    let start = idx * ANIM_FRAME_BYTES;
    if start + ANIM_FRAME_BYTES > ARROW_ANIM_88.len() {
        return;
    }
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: ANIM_SIZE,
            biHeight: ANIM_SIZE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: 0,
            biSizeImage: ANIM_FRAME_BYTES as u32,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [0],
    };
    unsafe {
        SetStretchBltMode(hdc, HALFTONE);
        SetBrushOrgEx(hdc, 0, 0, null_mut());
        StretchDIBits(
            hdc,
            x,
            y,
            dw,
            dh,
            0,
            0,
            ANIM_SIZE,
            ANIM_SIZE,
            ARROW_ANIM_88[start..].as_ptr() as *const c_void,
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

unsafe fn set_status(hwnd: HWND, text: &str) {
    let lbl = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
    if !lbl.is_null() {
        let wt = to_wide(text);
        SetWindowTextW(lbl, wt.as_ptr());
        InvalidateRect(lbl, null(), 1);
    }
}

unsafe fn make_child(
    parent: HWND,
    hinst: HINSTANCE,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    font: HFONT,
) -> HWND {
    let wc = to_wide(class);
    let wt = to_wide(text);
    let ctl = CreateWindowExW(
        0,
        wc.as_ptr(),
        wt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        hinst,
        null_mut(),
    );
    if !ctl.is_null() && !font.is_null() {
        SendMessageW(ctl, WM_SETFONT, font as usize, 1);
    }
    ctl
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(null());
            let mut dpi = GetDpiForWindow(hwnd) as i32;
            if dpi <= 0 {
                let hdc = GetDC(hwnd);
                dpi = GetDeviceCaps(hdc, 88); // LOGPIXELSX
                ReleaseDC(hwnd, hdc);
                if dpi <= 0 {
                    dpi = 96;
                }
            }
            let font_name = to_wide("Microsoft JhengHei UI");
            let font_title = CreateFontW(
                -scale(20, dpi), 0, 0, 0, FW_BOLD, 0, 0, 0,
                DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, font_name.as_ptr(),
            );
            let font_body = CreateFontW(
                -scale(13, dpi), 0, 0, 0, FW_NORMAL, 0, 0, 0,
                DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, font_name.as_ptr(),
            );
            let font_btn = CreateFontW(
                -scale(13, dpi), 0, 0, 0, FW_SEMIBOLD, 0, 0, 0,
                DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, font_name.as_ptr(),
            );
            let bg_brush = CreateSolidBrush(BG_COLOR);

            let s = |v: i32| scale(v, dpi);

            make_child(
                hwnd, hinst, "STATIC", APP_TITLE,
                SS_LEFT, s(124), s(26), s(470), s(30), 202, font_title,
            );
            make_child(
                hwnd, hinst, "STATIC",
                "內嵌 15 款 256×256 最高畫質流暢動態 .ani 游標  •  免管理員權限",
                SS_LEFT, s(124), s(60), s(470), s(22), 203, font_body,
            );
            make_child(
                hwnd, hinst, "STATIC",
                "提示：左側小貓為 Arrow.ani 即時動態預覽，套用後可於系統設定調整游標大小。",
                SS_LEFT, s(124), s(84), s(470), s(20), 204, font_body,
            );

            let status = detect_current_scheme();
            make_child(
                hwnd, hinst, "STATIC", &status,
                SS_LEFT, s(24), s(420), s(560), s(24), ID_LBL_STATUS, font_body,
            );

            // Row 1: Primary Actions
            make_child(
                hwnd, hinst, "BUTTON", "安裝並套用游標",
                WS_TABSTOP | BS_DEFPUSHBUTTON, s(24), s(454), s(166), s(38), ID_BTN_INSTALL, font_btn,
            );
            make_child(
                hwnd, hinst, "BUTTON", "還原 Windows 預設",
                WS_TABSTOP | BS_PUSHBUTTON, s(200), s(454), s(142), s(38), ID_BTN_RESTORE, font_btn,
            );
            make_child(
                hwnd, hinst, "BUTTON", "僅解壓游標檔…",
                WS_TABSTOP | BS_PUSHBUTTON, s(352), s(454), s(118), s(38), ID_BTN_EXTRACT, font_btn,
            );
            make_child(
                hwnd, hinst, "BUTTON", "指標設定",
                WS_TABSTOP | BS_PUSHBUTTON, s(480), s(454), s(104), s(38), ID_BTN_SETTINGS, font_btn,
            );

            // Row 2: Small uninstall action
            make_child(
                hwnd, hinst, "BUTTON", "解除安裝並刪除已複製的游標檔",
                WS_TABSTOP | BS_PUSHBUTTON, s(24), s(500), s(230), s(28), ID_BTN_UNINSTALL, font_body,
            );

            G_STATE.with(|cell| {
                *cell.borrow_mut() = Some(AppState {
                    bg_brush,
                    font_title,
                    font_body,
                    font_btn,
                    dpi,
                    anim_frame: 0,
                });
            });

            SetTimer(hwnd, TIMER_ANIM_ID, ANIM_DELAYS_MS[0], null());
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ANIM_ID {
                let next = G_STATE.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    guard.as_mut().map(|st| {
                        st.anim_frame = (st.anim_frame + 1) % ANIM_DELAYS_MS.len();
                        (st.dpi, st.anim_frame)
                    })
                });
                if let Some((d, frame)) = next {
                    let r = RECT {
                        left: scale(24, d),
                        top: scale(20, d),
                        right: scale(24 + 88, d),
                        bottom: scale(20 + 88, d),
                    };
                    InvalidateRect(hwnd, &r, 0);
                    SetTimer(hwnd, TIMER_ANIM_ID, ANIM_DELAYS_MS[frame], null());
                }
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            let brush = G_STATE.with(|cell| cell.borrow().as_ref().map(|st| st.bg_brush));
            if let Some(bg_brush) = brush {
                let hdc = wparam as HDC;
                SetBkMode(hdc, TRANSPARENT);
                let id = lparam as HWND;
                let title_hwnd = GetDlgItem(hwnd, 202);
                let status_hwnd = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
                if id == title_hwnd || id == status_hwnd {
                    SetTextColor(hdc, TEXT_DARK);
                } else {
                    SetTextColor(hdc, TEXT_MUTED);
                }
                return bg_brush as isize;
            }
            0
        }
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            let snap = G_STATE.with(|cell| cell.borrow().as_ref().map(|st| (st.dpi, st.anim_frame)));
            if let Some((d, frame)) = snap {
                paint_anim_frame(
                    hdc,
                    scale(24, d),
                    scale(20, d),
                    scale(88, d),
                    scale(88, d),
                    frame,
                );
                paint_preview_grid(
                    hdc,
                    scale(24, d),
                    scale(122, d),
                    scale(560, d),
                    scale(285, d),
                );
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            match id {
                ID_BTN_INSTALL => match install_and_apply() {
                    Ok(dir) => {
                        set_status(hwnd, &format!("已套用「{}」游標！", SCHEME_NAME));
                        msgbox(
                            hwnd,
                            &format!(
                                "已成功安裝並套用「{}」動態滑鼠游標！\n\n安裝位置：{}\n\n若覺得指標大小需要微調，請前往：\n設定 → 協助工具 → 滑鼠指標與觸控",
                                SCHEME_NAME,
                                dir.display()
                            ),
                            MB_OK | MB_ICONINFORMATION,
                        );
                    }
                    Err(e) => {
                        msgbox(hwnd, &format!("安裝失敗：{}", e), MB_OK | MB_ICONERROR);
                    }
                },
                ID_BTN_RESTORE => match restore_defaults() {
                    Ok(()) => {
                        set_status(hwnd, "目前狀態：已還原 Windows 預設游標");
                        msgbox(hwnd, "已還原為 Windows 預設滑鼠游標！", MB_OK | MB_ICONINFORMATION);
                    }
                    Err(e) => {
                        msgbox(hwnd, &format!("還原失敗：{}", e), MB_OK | MB_ICONERROR);
                    }
                },
                ID_BTN_EXTRACT => {
                    if let Some(folder) = pick_folder(hwnd) {
                        let target = folder.join(EXTRACT_DIR_NAME);
                        match extract_to_dir(&target) {
                            Ok(()) => {
                                set_status(hwnd, &format!("已解壓縮 15 個 .ani 至 {}", target.display()));
                                msgbox(
                                    hwnd,
                                    &format!("已將 15 個高解析度動態游標解壓縮至：\n{}", target.display()),
                                    MB_OK | MB_ICONINFORMATION,
                                );
                            }
                            Err(e) => {
                                msgbox(hwnd, &format!("解壓縮失敗：{}", e), MB_OK | MB_ICONERROR);
                            }
                        }
                    }
                }
                ID_BTN_SETTINGS => {
                    let op = to_wide("open");
                    let file = to_wide("control.exe");
                    let params = to_wide("main.cpl,,1");
                    ShellExecuteW(hwnd, op.as_ptr(), file.as_ptr(), params.as_ptr(), null(), SW_SHOW);
                }
                ID_BTN_UNINSTALL => {
                    let ans = msgbox(
                        hwnd,
                        &format!(
                            "確定要還原 Windows 預設游標，並刪除 %LOCALAPPDATA%\\Cursors\\{} 資料夾嗎？",
                            SUBDIR_NAME
                        ),
                        MB_YESNO | MB_ICONWARNING,
                    );
                    if ans == IDYES {
                        match uninstall_all() {
                            Ok(()) => {
                                set_status(hwnd, "目前狀態：已解除安裝並還原預設游標");
                                msgbox(hwnd, "已解除安裝並還原 Windows 預設游標。", MB_OK | MB_ICONINFORMATION);
                            }
                            Err(e) => {
                                msgbox(hwnd, &format!("解除安裝時發生錯誤：{}", e), MB_OK | MB_ICONERROR);
                            }
                        }
                    }
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ANIM_ID);
            if let Some(st) = G_STATE.with(|cell| cell.borrow_mut().take()) {
                DeleteObject(st.bg_brush);
                DeleteObject(st.font_title);
                DeleteObject(st.font_body);
                DeleteObject(st.font_btn);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_gui() -> i32 {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let cls_name = to_wide("FoldCatCursorsInstallerWnd");
        let h_icon = LoadIconW(hinst, 1usize as *const u16);
        let h_cur = LoadCursorW(null_mut(), IDC_ARROW as *const u16);
        let bg_brush = CreateSolidBrush(BG_COLOR);

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: h_icon,
            hCursor: h_cur,
            hbrBackground: bg_brush,
            lpszMenuName: null(),
            lpszClassName: cls_name.as_ptr(),
            hIconSm: h_icon,
        };
        if RegisterClassExW(&wc) == 0 {
            DeleteObject(bg_brush);
            return 1;
        }

        // Compute DPI-aware client rectangle using desktop DC
        let hdc = GetDC(null_mut());
        let mut dpi = GetDeviceCaps(hdc, 88);
        ReleaseDC(null_mut(), hdc);
        if dpi <= 0 {
            dpi = 96;
        }

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: scale(608, dpi),
            bottom: scale(542, dpi),
        };
        AdjustWindowRectEx(&mut rc, style, 0, 0);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;

        let title = to_wide(&format!("{}安裝器", APP_TITLE));
        let hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        if hwnd.is_null() {
            DeleteObject(bg_brush);
            return 1;
        }

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        DeleteObject(bg_brush);
        msg.wParam as i32
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 {
        match args[1].as_str() {
            "--install" => {
                let code = match install_and_apply() {
                    Ok(_) => 0,
                    Err(e) => {
                        msgbox(null_mut(), &format!("安裝失敗：{}", e), MB_OK | MB_ICONERROR);
                        1
                    }
                };
                std::process::exit(code);
            }
            "--restore" => {
                let code = match restore_defaults() {
                    Ok(()) => 0,
                    Err(e) => {
                        msgbox(null_mut(), &format!("還原失敗：{}", e), MB_OK | MB_ICONERROR);
                        1
                    }
                };
                std::process::exit(code);
            }
            "--extract" if args.len() >= 3 => {
                let code = match extract_to_dir(Path::new(&args[2])) {
                    Ok(()) => 0,
                    Err(e) => {
                        msgbox(null_mut(), &format!("解壓縮失敗：{}", e), MB_OK | MB_ICONERROR);
                        1
                    }
                };
                std::process::exit(code);
            }
            _ => {}
        }
    }
    let code = run_gui();
    std::process::exit(code);
}
