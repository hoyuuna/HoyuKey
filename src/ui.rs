use std::ptr::null_mut;
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, AddFontResourceExW, BeginPaint, BitBlt, CreateCompatibleBitmap,
    CreateCompatibleDC, DeleteDC, DeleteObject, EndPaint, InvalidateRect, ScreenToClient,
    SelectObject, StretchBlt, SetStretchBltMode, GetDIBits, SetDIBits, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HALFTONE, PAINTSTRUCT, SRCCOPY,
};
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_CONTROL, VK_DELETE};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetCursorPos,
    GetSystemMetrics, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW,
    SendMessageW, SetCursor, SetForegroundWindow, SetTimer, ShowWindow, CS_HREDRAW, CS_VREDRAW,
    IDC_ARROW, IDC_HAND, IDC_IBEAM, ICON_BIG, ICON_SMALL, SM_CXSCREEN, SM_CYSCREEN, SW_RESTORE,
    SW_SHOW, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NCMOUSEMOVE,
    WM_PAINT, WM_SETCURSOR, WM_SETICON, WM_TIMER, WNDCLASSW, WS_CAPTION, WS_EX_DLGMODALFRAME,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_MOUSEWHEEL: u32 = 0x020A;

// Quản lý cuộn nội dung (Scrollable content)
static SCROLL_Y: AtomicI32 = AtomicI32::new(0);
static TARGET_SCROLL_Y: AtomicI32 = AtomicI32::new(0);
static CHANGELOG_CARD_HEIGHT: AtomicI32 = AtomicI32::new(140);
const OFFICIAL_WEBSITE_URL: &str = "https://hoyukey.vercel.app/";

use crate::config::{CaseMode, Charset, Config, InputMethod, MacroEntry, SwitchKey};
use crate::tray::WM_APP_UPDATE_TRAY;
use crate::GLOBAL_STATE;

pub static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);
static GDIP_TOKEN: AtomicUsize = AtomicUsize::new(0);

// Timer ID cho animation 60 FPS
const TIMER_ID_ANIM: usize = 1001;

// Tiến trình hoạt họa các công tắc và thanh trượt (0 đến 1000 <=> 0.0 đến 1.0)
static MODERN_TONE_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static FREE_MARKING_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static SMART_ENGLISH_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static MODIFY_TONE_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static AUTO_RESTORE_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static SIMPLE_TELEX_PROGRESS: AtomicU32 = AtomicU32::new(0);
static DYNAMIC_CARET_PROGRESS: AtomicU32 = AtomicU32::new(0);
static INPUT_METHOD_PROGRESS: AtomicU32 = AtomicU32::new(0); // 0 = Telex, 1000 = VNI
static CHARSET_PROGRESS: AtomicU32 = AtomicU32::new(0); // 0 = Unicode, 500 = TCVN3, 1000 = VNI
static SWITCH_KEY_PROGRESS: AtomicU32 = AtomicU32::new(0);    // 0 = Ctrl+Shift, 1000 = Alt+Z
static SWITCH_KEY_ENABLED_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static SWITCH_KEY_ANIM: AtomicU32 = AtomicU32::new(1000);
static PAUSE_SHORTCUT_PROGRESS: AtomicU32 = AtomicU32::new(0);
static PAUSE_SHORTCUT_ANIM: AtomicU32 = AtomicU32::new(0);
static PAUSE_SHORTCUT_INPUT_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const V_BGRA_32: &[u8] = include_bytes!("../icon/v_32.bin");
const E_BGRA_32: &[u8] = include_bytes!("../icon/e_32.bin");

static START_WITH_WINDOWS_PROGRESS: AtomicU32 = AtomicU32::new(0);
static NOTIFY_STARTUP_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static NOTIFY_TOGGLE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static BEEP_ON_TOGGLE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static UPDATE_PRERELEASE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static AUTO_CHECK_UPDATES_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static MODE_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static AUTO_CAPS_LINE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static AUTO_CAPS_SENTENCE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static AUTO_PERIOD_ENTER_PROGRESS: AtomicU32 = AtomicU32::new(0);
static BROWSER_COMPAT_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static BROWSER_INPUT_ANIM: AtomicU32 = AtomicU32::new(1000);
static BROWSER_INPUT_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MACRO_ENABLED_PROGRESS: AtomicU32 = AtomicU32::new(0);
static MACRO_KEY_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MACRO_VAL_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MACRO_KEY_TEXT: Mutex<String> = Mutex::new(String::new());
static MACRO_VAL_TEXT: Mutex<String> = Mutex::new(String::new());
static MACRO_KEY_CURSOR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MACRO_VAL_CURSOR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MACRO_ITEM_PROGRESS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static MACRO_ITEM_APPEAR: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static MACRO_LIST_HEIGHT_ANIM: AtomicU32 = AtomicU32::new(48);
static CARET_BLINK_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static REMEMBER_APP_PROGRESS: AtomicU32 = AtomicU32::new(0);
static NERD_MODE_PROGRESS: AtomicU32 = AtomicU32::new(0);
static TOOLKIT_SHORTCUT_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static TOOLKIT_STATUS_TEXT: Mutex<String> = Mutex::new(String::new());
static CRASH_LOG_TEXT: Mutex<String> = Mutex::new(String::new());
static CRASH_COPIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn show_crash_log_popup(log: String) {
    *CRASH_LOG_TEXT.lock().unwrap() = log;
    CRASH_COPIED.store(false, Ordering::SeqCst);
    crate::updater::MODAL_STATE.store(6, Ordering::SeqCst);
    MODAL_ANIM_PROGRESS.store(0, Ordering::SeqCst);
    show_settings_window();
}
static RAM_LIMIT_PROGRESS: AtomicU32 = AtomicU32::new(0);
static RAM_LIMIT_ANIM: AtomicU32 = AtomicU32::new(0);

// Quản lý tìm kiếm trên Dashboard
static SEARCH_QUERY: Mutex<String> = Mutex::new(String::new());
static SEARCH_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SEARCH_SELECTED_ALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SEARCH_ANIM_PROGRESS: AtomicU32 = AtomicU32::new(1000);
static SEARCH_ENGINE: std::sync::LazyLock<Mutex<crate::engine::Engine>> = std::sync::LazyLock::new(|| Mutex::new(crate::engine::Engine::new()));
const TIMER_ID_CARET: usize = 1002;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SearchItemKind {
    Toggle,
    Action(u8),
}

pub struct SearchSettingItem {
    pub id: u32,
    pub title: &'static str,
    pub desc: &'static str,
    pub category: &'static str,
    pub keywords: &'static str,
    pub kind: SearchItemKind,
}

static ALL_SEARCH_ITEMS: &[SearchSettingItem] = &[
    SearchSettingItem {
        id: 1,
        title: "Chế độ gõ Tiếng Việt",
        desc: "Bấm để đổi chế độ hoặc dùng phím tắt",
        category: "Hệ thống",
        keywords: "tieng viet vietnamese bat tat on off che do go status phím tắt",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 2,
        title: "Kiểu gõ chính",
        desc: "Telex hoặc VNI",
        category: "Cài đặt đánh máy",
        keywords: "kieu go chinh kieu go telex vni phuong thuc input method",
        kind: SearchItemKind::Action(1),
    },
    SearchSettingItem {
        id: 24,
        title: "Bảng mã",
        desc: "Unicode, TCVN3 hoặc VNI-Windows",
        category: "Cài đặt đánh máy",
        keywords: "bang ma charset unicode tcvn3 abc vni windows font",
        kind: SearchItemKind::Action(1),
    },
    SearchSettingItem {
        id: 25,
        title: "Gõ tắt",
        desc: "Mở rộng từ viết tắt khi ngắt từ",
        category: "Cài đặt đánh máy",
        keywords: "go tat viet tat macro tu tat viet tat",
        kind: SearchItemKind::Action(6),
    },
    SearchSettingItem {
        id: 4,
        title: "Bỏ dấu kiểu mới",
        desc: "Đặt dấu ở âm thứ hai (hóa, thủy thay vì hoà, thuỷ)",
        category: "Cài đặt đánh máy",
        keywords: "bo dau kieu moi dat dau kieu moi modern tone hoa thuy hoa thu hoa thuy",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 3,
        title: "Bỏ dấu tự do",
        desc: "Gõ dấu hoặc thêm mũ ở bất kỳ vị trí nào trong từ",
        category: "Cài đặt đánh máy",
        keywords: "bo dau tu do free marking dau tu do mu telex dautudo",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 23,
        title: "Tự chỉnh dấu khi sửa từ",
        desc: "Tự động đổi vị trí dấu khi chèn ký tự vào giữa từ",
        category: "Cài đặt đánh máy",
        keywords: "tu chinh dau khi sua tu doi vi tri dau chen ky tu giua tu modify tone in word",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 5,
        title: "Nhận diện tiếng Anh",
        desc: "Giữ nguyên từ tiếng Anh thông dụng (file, fix, link, game)",
        category: "Cài đặt đánh máy",
        keywords: "nhan dien tieng anh smart english english file fix link game wifi",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 11,
        title: "Khôi phục phím khi gõ sai",
        desc: "Hoàn lại ký tự ban đầu khi nhập từ không hợp lệ",
        category: "Cài đặt đánh máy",
        keywords: "khoi phuc phim khi go sai auto restore hoan lai ky tu ban dau",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 7,
        title: "Telex giản lược",
        desc: "Không hoàn tác dấu, phím w đứng riêng ra chữ w",
        category: "Cài đặt đánh máy",
        keywords: "telex gian luoc simple telex khong hoan tac dau phim w dung rieng",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 8,
        title: "Tự động viết hoa đầu dòng",
        desc: "Viết hoa chữ cái đầu tiên khi mở đầu dòng mới",
        category: "Hỗ trợ viết",
        keywords: "tu dong viet hoa dau dong auto caps line viet hoa chu cai dau dong moi",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 9,
        title: "Tự động viết hoa sau dấu chấm",
        desc: "Viết hoa chữ cái đầu tiên sau các dấu ngắt câu (. ? !)",
        category: "Hỗ trợ viết",
        keywords: "tu dong viet hoa sau dau cham auto caps sentence ngat cau cham cau",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 10,
        title: "Tự động chấm câu khi xuống dòng",
        desc: "Thêm dấu chấm nếu chưa có khi nhấn Enter hoặc gửi",
        category: "Hỗ trợ viết",
        keywords: "tu dong cham cau khi xuong dong them dau cham enter auto period enter",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 12,
        title: "Tương thích trình duyệt",
        desc: "Khắc phục lỗi gõ trên thanh địa chỉ và gợi ý trình duyệt",
        category: "Nâng cao",
        keywords: "tuong thich trinh duyet browser compatibility chrome edge brave coc coc thanh dia chi",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 13,
        title: "Danh sách ứng dụng trình duyệt",
        desc: "Quản lý các trình duyệt web và ứng dụng web (Chromium, Firefox...)",
        category: "Nâng cao",
        keywords: "danh sach ung dung trinh duyet browser apps chromium firefox opera edge chrome coc coc",
        kind: SearchItemKind::Action(5),
    },
    SearchSettingItem {
        id: 14,
        title: "Ghi nhớ trạng thái theo ứng dụng",
        desc: "Tự động khôi phục chế độ E / V riêng cho từng cửa sổ ứng dụng",
        category: "Nâng cao",
        keywords: "ghi nho trang thai theo ung dung remember app state che do e v rieng tung cua so",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 24,
        title: "Tắt phím tắt tạm thời",
        desc: "Tự động tắt phím tắt chuyển đổi khi dùng các ứng dụng chỉ định",
        category: "Nâng cao",
        keywords: "tat phim tat tam thoi pause shortcut disable shortcut game ung dung chi dinh",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 15,
        title: "Phím tắt chuyển đổi",
        desc: "Chuyển nhanh giữa Tiếng Việt và Tiếng Anh",
        category: "Cài đặt HoyuKey",
        keywords: "phim tat chuyen doi switch key ctrl shift alt z chuyen nhanh giua tieng viet va tieng anh",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 16,
        title: "Khởi động cùng Windows",
        desc: "Tự động chạy HoyuKey khi đăng nhập máy tính",
        category: "Cài đặt HoyuKey",
        keywords: "khoi dong cung windows start with windows startup tu dong chay dang nhap may tinh",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 17,
        title: "Thông báo khi khởi động",
        desc: "HoyuKey đã kích hoạt và sẵn sàng!",
        category: "Cài đặt HoyuKey",
        keywords: "thong bao khi khoi dong notify on startup kich hoat va san sang",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 18,
        title: "Thông báo chuyển ngôn ngữ",
        desc: "Hiện thông báo mỗi khi bật hoặc tắt Tiếng Việt",
        category: "Hệ thống & Phím tắt",
        keywords: "thong bao chuyen ngon ngu notify on toggle bat hoac tat tieng viet",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 26,
        title: "Âm thanh khi chuyển ngôn ngữ",
        desc: "Phát tiếng bíp ngắn khi đổi chế độ bằng phím tắt",
        category: "Hệ thống & Phím tắt",
        keywords: "am thanh khi chuyen ngon ngu tieng bip beep unikey keu phim tat sound",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 21,
        title: "Điều chỉnh RAM chạy nền",
        desc: "Em <3 RAM hãy cho em RAM~",
        category: "Cài đặt HoyuKey",
        keywords: "dieu chinh ram chay nen limit ram toi uu ram tiet kiem bo nho em yeu ram",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 22,
        title: "Kiểm tra cập nhật ngay",
        desc: "Tìm kiếm và tải về phiên bản mới nhất từ máy chủ GitHub",
        category: "Giới thiệu",
        keywords: "kiem tra cap nhat ngay check update github tai ve phien ban moi",
        kind: SearchItemKind::Action(3),
    },
    SearchSettingItem {
        id: 20,
        title: "Cập nhật cả bản thử nghiệm",
        desc: "Bao gồm cả các bản thử nghiệm (pre-release) sớm nhất",
        category: "Giới thiệu",
        keywords: "cap nhat ca ban thu nghiem pre release prerelease beta thu nghiem som nhat",
        kind: SearchItemKind::Toggle,
    },
    SearchSettingItem {
        id: 25,
        title: "Công cụ chuyển mã (Toolkit)",
        desc: "Chuyển bảng mã, HOA/thường, bỏ dấu Clipboard & file .txt (Ctrl+Shift+F6)",
        category: "Công cụ",
        keywords: "cong cu chuyen ma toolkit clipboard unicode tcvn3 vni hoa thuong dau tu bo dau f6 file txt",
        kind: SearchItemKind::Action(7),
    },
    SearchSettingItem {
        id: 19,
        title: "Tự động kiểm tra cập nhật",
        desc: "Kiểm tra và thông báo phiên bản mới khi khởi động app",
        category: "Giới thiệu",
        keywords: "tu dong kiem tra cap nhat auto check updates kiem tra thong bao phien ban moi khoi dong app",
        kind: SearchItemKind::Toggle,
    },
];

pub fn normalize_vietnamese_for_search(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let unaccented = match lower {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            c => c,
        };
        result.push(unaccented);
    }
    result
}

pub fn get_filtered_search_items(query: &str) -> Vec<&'static SearchSettingItem> {
    let q_trimmed = query.trim();
    if q_trimmed.is_empty() {
        return Vec::new();
    }
    let q_norm = normalize_vietnamese_for_search(q_trimmed);
    let q_lower = q_trimmed.to_lowercase();

    ALL_SEARCH_ITEMS
        .iter()
        .filter(|item| {
            let title_norm = normalize_vietnamese_for_search(item.title);
            let desc_norm = normalize_vietnamese_for_search(item.desc);
            let cat_norm = normalize_vietnamese_for_search(item.category);
            let kw_norm = normalize_vietnamese_for_search(item.keywords);

            title_norm.contains(&q_norm)
                || desc_norm.contains(&q_norm)
                || cat_norm.contains(&q_norm)
                || kw_norm.contains(&q_norm)
                || item.title.to_lowercase().contains(&q_lower)
                || item.desc.to_lowercase().contains(&q_lower)
        })
        .collect()
}

fn get_current_username() -> String {
    if let std::result::Result::Ok(name) = std::env::var("USERNAME") {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let std::result::Result::Ok(profile) = std::env::var("USERPROFILE") {
        if let Some(name) = std::path::Path::new(&profile).file_name().and_then(|n| n.to_str()) {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    "Bạn".to_string()
}

fn get_item_toggle_progress(item_id: u32) -> f32 {
    let p = match item_id {
        1 => MODE_PROGRESS.load(Ordering::SeqCst),
        3 => FREE_MARKING_PROGRESS.load(Ordering::SeqCst),
        4 => MODERN_TONE_PROGRESS.load(Ordering::SeqCst),
        5 => SMART_ENGLISH_PROGRESS.load(Ordering::SeqCst),
        7 => SIMPLE_TELEX_PROGRESS.load(Ordering::SeqCst),
        8 => AUTO_CAPS_LINE_PROGRESS.load(Ordering::SeqCst),
        9 => AUTO_CAPS_SENTENCE_PROGRESS.load(Ordering::SeqCst),
        10 => AUTO_PERIOD_ENTER_PROGRESS.load(Ordering::SeqCst),
        11 => AUTO_RESTORE_PROGRESS.load(Ordering::SeqCst),
        12 => BROWSER_COMPAT_PROGRESS.load(Ordering::SeqCst),
        14 => REMEMBER_APP_PROGRESS.load(Ordering::SeqCst),
        15 => SWITCH_KEY_ENABLED_PROGRESS.load(Ordering::SeqCst),
        16 => START_WITH_WINDOWS_PROGRESS.load(Ordering::SeqCst),
        17 => NOTIFY_STARTUP_PROGRESS.load(Ordering::SeqCst),
        18 => NOTIFY_TOGGLE_PROGRESS.load(Ordering::SeqCst),
        26 => BEEP_ON_TOGGLE_PROGRESS.load(Ordering::SeqCst),
        19 => AUTO_CHECK_UPDATES_PROGRESS.load(Ordering::SeqCst),
        20 => UPDATE_PRERELEASE_PROGRESS.load(Ordering::SeqCst),
        21 => RAM_LIMIT_PROGRESS.load(Ordering::SeqCst),
        23 => MODIFY_TONE_PROGRESS.load(Ordering::SeqCst),
        24 => if GLOBAL_STATE.lock().unwrap().config.switch_key_enabled {
            PAUSE_SHORTCUT_PROGRESS.load(Ordering::SeqCst)
        } else {
            0
        },
        _ => 0,
    };
    let p_norm = p as f32 / 1000.0;
    1.0 - (1.0 - p_norm).powi(3)
}

unsafe fn measure_gdip_text_width(graphics: *mut GpGraphics, font: *mut GpFont, text: &str) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let wide = to_wide(text);
    let rect = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 2000.0,
        Height: 100.0,
    };
    let mut bound_box = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut format: *mut GpStringFormat = null_mut();
    GdipCreateStringFormat(0x00001000, 0, &mut format);
    GdipMeasureString(
        graphics,
        wide.as_ptr(),
        wide.len() as i32 - 1,
        font,
        &rect,
        format,
        &mut bound_box,
        null_mut(),
        null_mut(),
    );
    if !format.is_null() {
        GdipDeleteStringFormat(format);
    }
    bound_box.Width
}

unsafe fn truncate_text_to_width(graphics: *mut GpGraphics, font: *mut GpFont, text: &str, max_w: f32) -> String {
    let current_w = measure_gdip_text_width(graphics, font, text);
    if current_w <= max_w {
        return text.to_string();
    }
    let ellipsis = "...";
    let mut truncated = String::new();
    for ch in text.chars() {
        let mut test_str = truncated.clone();
        test_str.push(ch);
        test_str.push_str(ellipsis);
        if measure_gdip_text_width(graphics, font, &test_str) > max_w {
            break;
        }
        truncated.push(ch);
    }
    truncated.push_str(ellipsis);
    truncated
}

fn handle_search_item_click(item_id: u32, hwnd: HWND) {
    match item_id {
        1 => {
            crate::hook::toggle_vietnamese_mode();
        }
        2 => {
            start_page_transition(hwnd, 1, 1);
            return;
        }
        3 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.free_marking = !state.config.free_marking;
            state.config.save();
        }
        4 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.modern_tone = !state.config.modern_tone;
            state.config.save();
        }
        5 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.smart_english = !state.config.smart_english;
            state.config.save();
        }
        7 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.simple_telex = !state.config.simple_telex;
            state.config.save();
        }
        8 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.auto_caps_line = !state.config.auto_caps_line;
            state.config.save();
        }
        9 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.auto_caps_sentence = !state.config.auto_caps_sentence;
            state.config.save();
        }
        10 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.auto_period_enter = !state.config.auto_period_enter;
            state.config.save();
        }
        11 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.auto_restore = !state.config.auto_restore;
            state.config.save();
        }
        12 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.browser_compatibility = !state.config.browser_compatibility;
            state.config.save();
        }
        13 => {
            start_page_transition(hwnd, 5, 1);
            return;
        }
        14 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.remember_app_state = !state.config.remember_app_state;
            state.config.save();
        }
        15 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            let new_val = !state.config.switch_key_enabled;
            state.config.switch_key_enabled = new_val;
            if !new_val {
                state.config.pause_shortcut = false;
            }
            state.config.save();
        }
        16 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.start_with_windows = !state.config.start_with_windows;
            let val = state.config.start_with_windows;
            state.config.save();
            crate::autostart::set_autostart(val);
        }
        17 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.notify_on_startup = !state.config.notify_on_startup;
            state.config.save();
        }
        18 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.notify_on_toggle = !state.config.notify_on_toggle;
            state.config.save();
        }
        19 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.auto_check_updates = !state.config.auto_check_updates;
            state.config.save();
        }
        20 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.update_prerelease = !state.config.update_prerelease;
            state.config.save();
        }
        21 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.limit_ram = !state.config.limit_ram;
            crate::apply_ram_limiter(&state.config);
            state.config.save();
        }
        22 => {
            start_page_transition(hwnd, 3, 1);
            return;
        }
        23 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.modify_tone_in_word = !state.config.modify_tone_in_word;
            state.config.save();
        }
        24 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            if state.config.switch_key_enabled {
                state.config.pause_shortcut = !state.config.pause_shortcut;
                state.config.save();
            }
        }
        25 => {
            start_page_transition(hwnd, 7, 1);
            return;
        }
        26 => {
            let mut state = GLOBAL_STATE.lock().unwrap();
            state.config.beep_on_toggle = !state.config.beep_on_toggle;
            state.config.save();
        }
        _ => {}
    }
    unsafe {
        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

// Quản lý trang và hiệu ứng chuyển trang (Smooth Page Transition Animation)
static CURRENT_PAGE: AtomicU8 = AtomicU8::new(0);
static TARGET_PAGE: AtomicU8 = AtomicU8::new(0);
static TRANSITION_PROGRESS: AtomicU32 = AtomicU32::new(1000); // 1000 = đứng yên
static TRANSITION_DIR: AtomicI32 = AtomicI32::new(0);         // 1: sang trái, -1: sang phải

// Quản lý hover item
static HOVER_ITEM: AtomicI32 = AtomicI32::new(-1);

// Quản lý hoạt họa Modal Popup (Bật ra mượt mà 0 đến 1000)
static MODAL_ANIM_PROGRESS: AtomicU32 = AtomicU32::new(0);

pub fn trigger_modal_open(hwnd: HWND) {
    MODAL_ANIM_PROGRESS.store(0, Ordering::SeqCst);
    unsafe {
        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

pub fn close_modal_anim(hwnd: HWND) {
    MODAL_ANIM_PROGRESS.store(0, Ordering::SeqCst);
    unsafe {
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

// Nhúng trực tiếp font Google Sans
const FONT_GOOGLE_SANS_REGULAR: &[u8] = include_bytes!("../fonts/GoogleSans-Regular.ttf");
const FONT_GOOGLE_SANS_BOLD: &[u8] = include_bytes!("../fonts/GoogleSans-Bold.ttf");

// Nhúng logo Premultiplied ARGB
const LOGO_BGRA_128: &[u8] = include_bytes!("../icon/logo_128.bin");
const LOGO_BGRA_32: &[u8] = include_bytes!("../icon/logo_32.bin");

// Bảng màu Shadcn UI Zinc Dark
const ARGB_BG: u32 = 0xFF09090B;              // #09090b
const ARGB_CARD_BG: u32 = 0xFF141417;         // #141417
const ARGB_CARD_HOVER: u32 = 0xFF1E1E23;      // #1e1e23
const ARGB_CARD_BORDER: u32 = 0xFF27272A;     // #27272a
const ARGB_DIVIDER: u32 = 0xFF202024;         // #202024
const ARGB_TEXT_PRIMARY: u32 = 0xFFF4F4F5;    // #f4f4f5
const ARGB_TEXT_MUTED: u32 = 0xFFA1A1AA;      // #a1a1aa
const _ARGB_STATUS_GREEN: u32 = 0xFF22C55E;    // #22c55e
const ARGB_STATUS_MUTED: u32 = 0xFF71717A;    // #71717a
const ARGB_PILL_TRACK: u32 = 0xFF1C1C20;      // #1c1c20
const ARGB_WHITE: u32 = 0xFFFAFAFA;           // #fafafa
const ARGB_WHITE_HOVER: u32 = 0xFFE4E4E7;     // #e4e4e7
const ARGB_TEXT_DARK: u32 = 0xFF09090B;       // #09090b
const ARGB_DANGER_TEXT: u32 = 0xFFEF4444;     // #ef4444
const ARGB_DANGER_BORDER: u32 = 0xFF3F1D1D;   // #3f1d1d
const ARGB_DANGER_HOVER: u32 = 0xFF2D1515;
const ARGB_ALERT_BG: u32 = 0x22F59E0B;
const ARGB_ALERT_BORDER: u32 = 0x55F59E0B;
const ARGB_ALERT_TEXT: u32 = 0xFFFBBF24;    // #2d1515
const ARGB_MODAL_BG: u32 = 0xFF16161A;        // Nền modal
const ARGB_MODAL_BORDER: u32 = 0xFF2E2E34;    // Viền modal

pub fn init_ui_subsystems() {
    unsafe {
        if GDIP_TOKEN.load(Ordering::SeqCst) == 0 {
            let mut token: usize = 0;
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                DebugEventCallback: 0,
                SuppressBackgroundThread: 0,
                SuppressExternalCodecs: 0,
            };
            if GdiplusStartup(&mut token, &input, null_mut()) == 0 {
                GDIP_TOKEN.store(token, Ordering::SeqCst);
            }
        }

        static FONTS_LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !FONTS_LOADED.swap(true, Ordering::SeqCst) {
            let mut c_fonts: u32 = 0;
            AddFontMemResourceEx(
                FONT_GOOGLE_SANS_REGULAR.as_ptr() as _,
                FONT_GOOGLE_SANS_REGULAR.len() as u32,
                null_mut(),
                &mut c_fonts,
            );
            AddFontMemResourceEx(
                FONT_GOOGLE_SANS_BOLD.as_ptr() as _,
                FONT_GOOGLE_SANS_BOLD.len() as u32,
                null_mut(),
                &mut c_fonts,
            );

            let p1 = to_wide("fonts\\GoogleSans-Regular.ttf");
            let p2 = to_wide("fonts\\GoogleSans-Bold.ttf");
            AddFontResourceExW(p1.as_ptr(), 0x10, null_mut());
            AddFontResourceExW(p2.as_ptr(), 0x10, null_mut());
        }
    }
}

pub fn shutdown_ui_subsystems() {
    unsafe {
        let mut lock = CACHED_FONTS.lock().unwrap();
        if let Some(fonts) = lock.take() {
            GdipDeleteFont(fonts.font_title);
            GdipDeleteFont(fonts.font_sub_title);
            GdipDeleteFont(fonts.font_modal_title);
            GdipDeleteFont(fonts.font_bold);
            GdipDeleteFont(fonts.font_desc);
            GdipDeleteFont(fonts.font_section);
            GdipDeleteFont(fonts.font_tab);
            GdipDeleteFont(fonts.font_btn);
            if !fonts.family.is_null() {
                GdipDeleteFontFamily(fonts.family);
            }
        }
    }
    let token = GDIP_TOKEN.swap(0, Ordering::SeqCst);
    if token != 0 {
        unsafe {
            GdiplusShutdown(token);
        }
    }
}

pub fn create_settings_window(hinstance: HMODULE) -> HWND {
    init_ui_subsystems();

    let class_name = to_wide("HoyuKey_ShadcnSettingsClass");
    let window_title = to_wide("HoyuKey Dashboard");

    let app_icon = crate::tray::create_hicon_from_bgra(LOGO_BGRA_32, 32);

    unsafe {
        let wnd_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: app_icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };

        static CLASS_REGISTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !CLASS_REGISTERED.swap(true, Ordering::SeqCst) {
            RegisterClassW(&wnd_class);
        }

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 520,
            bottom: 660,
        };
        AdjustWindowRectEx(
            &mut rect,
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            WS_EX_DLGMODALFRAME,
        );

        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;

        let hwnd = CreateWindowExW(
            WS_EX_DLGMODALFRAME,
            class_name.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            width,
            height,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        );

        SendMessageW(hwnd, WM_SETICON, ICON_BIG as _, app_icon as _);
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as _, app_icon as _);

        SETTINGS_HWND.store(hwnd as isize, Ordering::SeqCst);
        hwnd
    }
}

pub fn close_settings_window(hwnd: HWND) {
    unsafe {
        KillTimer(hwnd, TIMER_ID_ANIM);
        DestroyWindow(hwnd);
    }
    SETTINGS_HWND.store(0, Ordering::SeqCst);
    shutdown_ui_subsystems();
    let config = GLOBAL_STATE.lock().unwrap().config.clone();
    crate::apply_ram_limiter(&config);
}

pub fn show_settings_window() {
    let mut hwnd = SETTINGS_HWND.load(Ordering::SeqCst) as HWND;
    if hwnd.is_null() {
        let hinstance = unsafe { GetModuleHandleW(null_mut()) };
        hwnd = create_settings_window(hinstance);
    }
    if hwnd != null_mut() {
        let mut state = GLOBAL_STATE.lock().unwrap();
        state.config.start_with_windows = crate::autostart::is_autostart_enabled();
        MODERN_TONE_PROGRESS.store(if state.config.modern_tone { 1000 } else { 0 }, Ordering::SeqCst);
        FREE_MARKING_PROGRESS.store(if state.config.free_marking { 1000 } else { 0 }, Ordering::SeqCst);
        SMART_ENGLISH_PROGRESS.store(if state.config.smart_english { 1000 } else { 0 }, Ordering::SeqCst);
        MODIFY_TONE_PROGRESS.store(if state.config.modify_tone_in_word { 1000 } else { 0 }, Ordering::SeqCst);
        AUTO_RESTORE_PROGRESS.store(if state.config.auto_restore { 1000 } else { 0 }, Ordering::SeqCst);
        let is_telex = state.config.input_method == InputMethod::Telex;
        SIMPLE_TELEX_PROGRESS.store(if is_telex && state.config.simple_telex { 1000 } else { 0 }, Ordering::SeqCst);
        DYNAMIC_CARET_PROGRESS.store(if state.config.dynamic_caret { 1000 } else { 0 }, Ordering::SeqCst);
        INPUT_METHOD_PROGRESS.store(if state.config.input_method == InputMethod::Vni { 1000 } else { 0 }, Ordering::SeqCst);
        CHARSET_PROGRESS.store(match state.config.charset {
            Charset::Unicode => 0,
            Charset::Tcvn3 => 500,
            Charset::VniWindows => 1000,
        }, Ordering::SeqCst);
        {
            let mut item_prog = MACRO_ITEM_PROGRESS.lock().unwrap();
            *item_prog = state.config.macros.iter().map(|m| if m.enabled { 1000 } else { 0 }).collect();
            let mut item_app = MACRO_ITEM_APPEAR.lock().unwrap();
            *item_app = vec![1000; state.config.macros.len()];
            let target_h = if state.config.macros.is_empty() { 48 } else { (state.config.macros.len() as u32) * 48 + 8 };
            MACRO_LIST_HEIGHT_ANIM.store(target_h, Ordering::SeqCst);
        }
        SWITCH_KEY_PROGRESS.store(if state.config.switch_key == SwitchKey::AltZ { 1000 } else { 0 }, Ordering::SeqCst);
        SWITCH_KEY_ENABLED_PROGRESS.store(if state.config.switch_key_enabled { 1000 } else { 0 }, Ordering::SeqCst);
        SWITCH_KEY_ANIM.store(if state.config.switch_key_enabled { 1000 } else { 0 }, Ordering::SeqCst);
        let pause_active = state.config.switch_key_enabled && state.config.pause_shortcut;
        PAUSE_SHORTCUT_PROGRESS.store(if pause_active { 1000 } else { 0 }, Ordering::SeqCst);
        PAUSE_SHORTCUT_ANIM.store(if pause_active { 1000 } else { 0 }, Ordering::SeqCst);
        PAUSE_SHORTCUT_INPUT_FOCUSED.store(false, Ordering::SeqCst);
        START_WITH_WINDOWS_PROGRESS.store(if state.config.start_with_windows { 1000 } else { 0 }, Ordering::SeqCst);
        NOTIFY_STARTUP_PROGRESS.store(if state.config.notify_on_startup { 1000 } else { 0 }, Ordering::SeqCst);
        NOTIFY_TOGGLE_PROGRESS.store(if state.config.notify_on_toggle { 1000 } else { 0 }, Ordering::SeqCst);
        BEEP_ON_TOGGLE_PROGRESS.store(if state.config.beep_on_toggle { 1000 } else { 0 }, Ordering::SeqCst);
        UPDATE_PRERELEASE_PROGRESS.store(if state.config.update_prerelease { 1000 } else { 0 }, Ordering::SeqCst);
        AUTO_CHECK_UPDATES_PROGRESS.store(if state.config.auto_check_updates { 1000 } else { 0 }, Ordering::SeqCst);
        MODE_PROGRESS.store(if state.config.enabled { 1000 } else { 0 }, Ordering::SeqCst);
        AUTO_CAPS_LINE_PROGRESS.store(if state.config.auto_caps_line { 1000 } else { 0 }, Ordering::SeqCst);
        AUTO_CAPS_SENTENCE_PROGRESS.store(if state.config.auto_caps_sentence { 1000 } else { 0 }, Ordering::SeqCst);
        AUTO_PERIOD_ENTER_PROGRESS.store(if state.config.auto_period_enter { 1000 } else { 0 }, Ordering::SeqCst);
        MACRO_ENABLED_PROGRESS.store(if state.config.macro_enabled { 1000 } else { 0 }, Ordering::SeqCst);
        BROWSER_COMPAT_PROGRESS.store(if state.config.browser_compatibility { 1000 } else { 0 }, Ordering::SeqCst);
        BROWSER_INPUT_ANIM.store(if state.config.browser_compatibility { 1000 } else { 0 }, Ordering::SeqCst);
        BROWSER_INPUT_FOCUSED.store(false, Ordering::SeqCst);
        REMEMBER_APP_PROGRESS.store(if state.config.remember_app_state { 1000 } else { 0 }, Ordering::SeqCst);
        NERD_MODE_PROGRESS.store(if state.config.nerd_mode { 1000 } else { 0 }, Ordering::SeqCst);
        TOOLKIT_SHORTCUT_PROGRESS.store(if state.config.toolkit_shortcut_enabled { 1000 } else { 0 }, Ordering::SeqCst);
        RAM_LIMIT_PROGRESS.store(if state.config.limit_ram { 1000 } else { 0 }, Ordering::SeqCst);
        RAM_LIMIT_ANIM.store(if state.config.limit_ram { 1000 } else { 0 }, Ordering::SeqCst);
        HOVER_ITEM.store(-1, Ordering::SeqCst);
        CURRENT_PAGE.store(0, Ordering::SeqCst);
        TARGET_PAGE.store(0, Ordering::SeqCst);
        TRANSITION_PROGRESS.store(1000, Ordering::SeqCst);
        SCROLL_Y.store(0, Ordering::SeqCst);
        TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
        MODAL_ANIM_PROGRESS.store(0, Ordering::SeqCst);
        drop(state);

        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            InvalidateRect(hwnd, null_mut(), 0);
        }
    }
}

pub fn show_settings_page(page: u8) {
    show_settings_window();
    let hwnd = SETTINGS_HWND.load(Ordering::SeqCst) as HWND;
    if hwnd != null_mut() {
        CURRENT_PAGE.store(page, Ordering::SeqCst);
        TARGET_PAGE.store(page, Ordering::SeqCst);
        TRANSITION_PROGRESS.store(1000, Ordering::SeqCst);
        SCROLL_Y.store(0, Ordering::SeqCst);
        TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
        if page == 3 {
            crate::updater::ensure_changelog_loaded(hwnd);
        }
        unsafe {
            InvalidateRect(hwnd, null_mut(), 0);
        }
    }
}

pub fn notify_mode_changed(_enabled: bool) {
    let hwnd = SETTINGS_HWND.load(Ordering::SeqCst) as HWND;
    if hwnd != null_mut() {
        unsafe {
            SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
            InvalidateRect(hwnd, null_mut(), 0);
        }
    }
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bitmap = CreateCompatibleBitmap(hdc, w, h);
            let old_bm = SelectObject(mem_dc, mem_bitmap);

            let config = {
                let state = GLOBAL_STATE.lock().unwrap();
                state.config.clone()
            };

            paint_shadcn_ui(mem_dc, w, h, &config);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);

            SelectObject(mem_dc, old_bm);
            DeleteObject(mem_bitmap);
            DeleteDC(mem_dc);

            EndPaint(hwnd, &ps);
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut tme);

            let x = (lparam & 0xFFFF) as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i32;
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let w = rect.right - rect.left;

            let current_page = CURRENT_PAGE.load(Ordering::SeqCst);
            let new_hover = get_hovered_item(x, y, w, current_page);
            let old_hover = HOVER_ITEM.swap(new_hover, Ordering::SeqCst);

            if new_hover != old_hover {
                InvalidateRect(hwnd, null_mut(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            let old_hover = HOVER_ITEM.swap(-1, Ordering::SeqCst);
            if old_hover != -1 {
                InvalidateRect(hwnd, null_mut(), 0);
            }
            0
        }
        WM_NCMOUSEMOVE => {
            let old_hover = HOVER_ITEM.swap(-1, Ordering::SeqCst);
            if old_hover != -1 {
                InvalidateRect(hwnd, null_mut(), 0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TIMER => {
            if wparam as usize == TIMER_ID_ANIM {
                let config = {
                    let state = GLOBAL_STATE.lock().unwrap();
                    state.config.clone()
                };

                let mut still_animating = false;

                // 1. Page transition slide animation (nhanh, dứt khoát chỉ trong 5-6 frame)
                let curr_trans = TRANSITION_PROGRESS.load(Ordering::SeqCst);
                if curr_trans < 1000 {
                    still_animating = true;
                    let diff = 1000 - curr_trans as i32;
                    let next = if diff <= 40 {
                        1000
                    } else {
                        let step = (diff / 2).max(140);
                        (curr_trans as i32 + step).min(1000) as u32
                    };
                    TRANSITION_PROGRESS.store(next, Ordering::SeqCst);
                    if next == 1000 {
                        let target = TARGET_PAGE.load(Ordering::SeqCst);
                        CURRENT_PAGE.store(target, Ordering::SeqCst);
                    }
                }

                // 2. Helper cập nhật mượt mà, dứt khoát cho tất cả các switch
                let mut advance_anim = |target: u32, current_atom: &AtomicU32| {
                    let curr = current_atom.load(Ordering::SeqCst);
                    if curr != target {
                        still_animating = true;
                        let diff = target as i32 - curr as i32;
                        let next = if diff.abs() <= 35 {
                            target
                        } else {
                            let step = (diff / 2).clamp(-250, 250);
                            let step = if step.abs() < 60 { if diff > 0 { 60 } else { -60 } } else { step };
                            (curr as i32 + step).clamp(0, 1000) as u32
                        };
                        current_atom.store(next, Ordering::SeqCst);
                    }
                };

                advance_anim(if config.enabled { 1000 } else { 0 }, &MODE_PROGRESS);
                advance_anim(if config.modern_tone { 1000 } else { 0 }, &MODERN_TONE_PROGRESS);
                advance_anim(if config.free_marking { 1000 } else { 0 }, &FREE_MARKING_PROGRESS);
                advance_anim(if config.smart_english { 1000 } else { 0 }, &SMART_ENGLISH_PROGRESS);
                advance_anim(if config.modify_tone_in_word { 1000 } else { 0 }, &MODIFY_TONE_PROGRESS);
                advance_anim(if config.auto_restore { 1000 } else { 0 }, &AUTO_RESTORE_PROGRESS);
                let is_telex = config.input_method == InputMethod::Telex;
                advance_anim(if is_telex && config.simple_telex { 1000 } else { 0 }, &SIMPLE_TELEX_PROGRESS);
                advance_anim(if config.dynamic_caret { 1000 } else { 0 }, &DYNAMIC_CARET_PROGRESS);
                advance_anim(if config.input_method == InputMethod::Vni { 1000 } else { 0 }, &INPUT_METHOD_PROGRESS);
                advance_anim(match config.charset {
                    Charset::Unicode => 0,
                    Charset::Tcvn3 => 500,
                    Charset::VniWindows => 1000,
                }, &CHARSET_PROGRESS);
                advance_anim(if config.switch_key == SwitchKey::AltZ { 1000 } else { 0 }, &SWITCH_KEY_PROGRESS);
                advance_anim(if config.switch_key_enabled { 1000 } else { 0 }, &SWITCH_KEY_ENABLED_PROGRESS);
                advance_anim(if config.switch_key_enabled { 1000 } else { 0 }, &SWITCH_KEY_ANIM);
                let pause_active = config.switch_key_enabled && config.pause_shortcut;
                advance_anim(if pause_active { 1000 } else { 0 }, &PAUSE_SHORTCUT_PROGRESS);
                advance_anim(if pause_active { 1000 } else { 0 }, &PAUSE_SHORTCUT_ANIM);
                advance_anim(if config.start_with_windows { 1000 } else { 0 }, &START_WITH_WINDOWS_PROGRESS);
                advance_anim(if config.notify_on_startup { 1000 } else { 0 }, &NOTIFY_STARTUP_PROGRESS);
                advance_anim(if config.notify_on_toggle { 1000 } else { 0 }, &NOTIFY_TOGGLE_PROGRESS);
                advance_anim(if config.beep_on_toggle { 1000 } else { 0 }, &BEEP_ON_TOGGLE_PROGRESS);
                advance_anim(if config.update_prerelease { 1000 } else { 0 }, &UPDATE_PRERELEASE_PROGRESS);
                advance_anim(if config.auto_check_updates { 1000 } else { 0 }, &AUTO_CHECK_UPDATES_PROGRESS);
                advance_anim(if config.auto_caps_line { 1000 } else { 0 }, &AUTO_CAPS_LINE_PROGRESS);
                advance_anim(if config.auto_caps_sentence { 1000 } else { 0 }, &AUTO_CAPS_SENTENCE_PROGRESS);
                advance_anim(if config.auto_period_enter { 1000 } else { 0 }, &AUTO_PERIOD_ENTER_PROGRESS);
                advance_anim(if config.macro_enabled { 1000 } else { 0 }, &MACRO_ENABLED_PROGRESS);
                advance_anim(if config.browser_compatibility { 1000 } else { 0 }, &BROWSER_COMPAT_PROGRESS);
                advance_anim(if config.browser_compatibility { 1000 } else { 0 }, &BROWSER_INPUT_ANIM);
                advance_anim(if config.remember_app_state { 1000 } else { 0 }, &REMEMBER_APP_PROGRESS);
                advance_anim(if config.nerd_mode { 1000 } else { 0 }, &NERD_MODE_PROGRESS);
                advance_anim(if config.toolkit_shortcut_enabled { 1000 } else { 0 }, &TOOLKIT_SHORTCUT_PROGRESS);
                advance_anim(if config.limit_ram { 1000 } else { 0 }, &RAM_LIMIT_PROGRESS);
                advance_anim(if config.limit_ram { 1000 } else { 0 }, &RAM_LIMIT_ANIM);
                advance_anim(1000, &SEARCH_ANIM_PROGRESS);

                {
                    let mut item_prog = MACRO_ITEM_PROGRESS.lock().unwrap();
                    if item_prog.len() != config.macros.len() {
                        *item_prog = config.macros.iter().map(|m| if m.enabled { 1000 } else { 0 }).collect();
                    } else {
                        for (i, m) in config.macros.iter().enumerate() {
                            let target = if m.enabled { 1000 } else { 0 };
                            let curr = item_prog[i];
                            if curr != target {
                                still_animating = true;
                                let diff = target as i32 - curr as i32;
                                let next = if diff.abs() <= 35 {
                                    target
                                } else {
                                    let step = (diff / 2).clamp(-250, 250);
                                    let step = if step.abs() < 60 { if diff > 0 { 60 } else { -60 } } else { step };
                                    (curr as i32 + step).clamp(0, 1000) as u32
                                };
                                item_prog[i] = next;
                            }
                        }
                    }

                    let mut item_app = MACRO_ITEM_APPEAR.lock().unwrap();
                    if item_app.len() != config.macros.len() {
                        *item_app = vec![1000; config.macros.len()];
                    } else {
                        for val in item_app.iter_mut() {
                            if *val < 1000 {
                                still_animating = true;
                                let diff = 1000 - *val as i32;
                                let step = if diff <= 35 { diff } else { (diff / 2).max(60) };
                                *val = (*val as i32 + step).min(1000) as u32;
                            }
                        }
                    }

                    let target_h = if config.macros.is_empty() { 48 } else { (config.macros.len() as u32) * 48 + 8 };
                    let curr_h = MACRO_LIST_HEIGHT_ANIM.load(Ordering::SeqCst);
                    if curr_h != target_h {
                        still_animating = true;
                        let diff = target_h as i32 - curr_h as i32;
                        let step = if diff.abs() <= 2 { diff } else { (diff as f32 * 0.35).round() as i32 };
                        let step = if step == 0 { if diff > 0 { 1 } else { -1 } } else { step };
                        MACRO_LIST_HEIGHT_ANIM.store((curr_h as i32 + step).max(48) as u32, Ordering::SeqCst);
                    }
                }

                // 3. Easing cuộn nội dung mượt mà 60 FPS (tự động kẹp theo max_scroll động)
                let page = CURRENT_PAGE.load(Ordering::SeqCst);
                let max_scroll = get_max_scroll_for_page(page);
                let target_scroll = TARGET_SCROLL_Y.load(Ordering::SeqCst).min(max_scroll);
                if target_scroll != TARGET_SCROLL_Y.load(Ordering::SeqCst) {
                    TARGET_SCROLL_Y.store(target_scroll, Ordering::SeqCst);
                }
                let curr_scroll = SCROLL_Y.load(Ordering::SeqCst);
                if curr_scroll != target_scroll {
                    still_animating = true;
                    let diff = target_scroll - curr_scroll;
                    let step = if diff.abs() <= 2 {
                        diff
                    } else {
                        (diff as f32 * 0.35).round() as i32
                    };
                    SCROLL_Y.store(curr_scroll + step, Ordering::SeqCst);
                }

                // 4. Modal Popup Pop-out Animation
                let modal_state = crate::updater::MODAL_STATE.load(Ordering::SeqCst);
                if modal_state > 0 {
                    let curr_modal_anim = MODAL_ANIM_PROGRESS.load(Ordering::SeqCst);
                    if curr_modal_anim < 1000 {
                        still_animating = true;
                        let diff = 1000 - curr_modal_anim;
                        let next = if diff <= 40 {
                            1000
                        } else {
                            let step = (diff / 2).max(80);
                            (curr_modal_anim + step).min(1000)
                        };
                        MODAL_ANIM_PROGRESS.store(next, Ordering::SeqCst);
                    }
                }

                InvalidateRect(hwnd, null_mut(), 0);

                if !still_animating {
                    KillTimer(hwnd, TIMER_ID_ANIM);
                }
            } else if wparam as usize == TIMER_ID_CARET {
                let p = CURRENT_PAGE.load(Ordering::SeqCst);
                let blink_active = (p == 0 && SEARCH_FOCUSED.load(Ordering::SeqCst))
                    || (p == 6 && (MACRO_KEY_FOCUSED.load(Ordering::SeqCst) || MACRO_VAL_FOCUSED.load(Ordering::SeqCst)));
                if blink_active {
                    let prev = CARET_BLINK_ON.load(Ordering::SeqCst);
                    CARET_BLINK_ON.store(!prev, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i32;
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let w = rect.right - rect.left;
            handle_mouse_click(hwnd, x, y, w);
            0
        }
        WM_SETCURSOR => {
            let mut pt: POINT = std::mem::zeroed();
            GetCursorPos(&mut pt);
            ScreenToClient(hwnd, &mut pt);

            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let w = rect.right - rect.left;

            let current_page = CURRENT_PAGE.load(Ordering::SeqCst);
            let hover = get_hovered_item(pt.x, pt.y, w, current_page);
            if hover == 100 || hover == 72 || hover == 74 || hover == 77 || hover == 78 {
                SetCursor(LoadCursorW(null_mut(), IDC_IBEAM));
                1
            } else if hover != -1 {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                1
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_KEYDOWN => {
            let page = CURRENT_PAGE.load(Ordering::SeqCst);
            if page == 0 && SEARCH_FOCUSED.load(Ordering::SeqCst) {
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let vk = wparam as usize;

                if ctrl && vk == 0x41 /* 'A' */ {
                    SEARCH_SELECTED_ALL.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ctrl && vk == 0x43 /* 'C' */ {
                    let q = SEARCH_QUERY.lock().unwrap().clone();
                    unsafe { crate::hook::set_clipboard_text(&q); }
                    return 0;
                } else if ctrl && vk == 0x58 /* 'X' */ {
                    let mut q = SEARCH_QUERY.lock().unwrap();
                    let was_empty = q.is_empty();
                    unsafe { crate::hook::set_clipboard_text(&q); }
                    q.clear();
                    SEARCH_ENGINE.lock().unwrap().reset();
                    SEARCH_SELECTED_ALL.store(false, Ordering::SeqCst);
                    drop(q);
                    if !was_empty {
                        SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                    SCROLL_Y.store(0, Ordering::SeqCst);
                    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ctrl && vk == 0x56 /* 'V' */ {
                    if let Some(text) = unsafe { crate::hook::get_clipboard_text() } {
                        let mut q = SEARCH_QUERY.lock().unwrap();
                        let was_empty = q.is_empty();
                        let was_sel = SEARCH_SELECTED_ALL.swap(false, Ordering::SeqCst);
                        if was_sel {
                            q.clear();
                        }
                        for ch in text.chars() {
                            if !ch.is_control() && q.chars().count() < 40 {
                                q.push(ch);
                            }
                        }
                        SEARCH_ENGINE.lock().unwrap().reset();
                        let now_empty = q.is_empty();
                        drop(q);
                        if was_empty != now_empty {
                            SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                            SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                        }
                        SCROLL_Y.store(0, Ordering::SeqCst);
                        TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                } else if vk == VK_DELETE as usize {
                    let mut q = SEARCH_QUERY.lock().unwrap();
                    let was_empty = q.is_empty();
                    q.clear();
                    SEARCH_ENGINE.lock().unwrap().reset();
                    SEARCH_SELECTED_ALL.store(false, Ordering::SeqCst);
                    drop(q);
                    if !was_empty {
                        SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                    SCROLL_Y.store(0, Ordering::SeqCst);
                    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                }
            } else if page == 5 && BROWSER_INPUT_FOCUSED.load(Ordering::SeqCst) {
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let vk = wparam as usize;
                if ctrl && vk == 0x56 /* 'V' */ {
                    if let Some(text) = unsafe { crate::hook::get_clipboard_text() } {
                        let mut state = GLOBAL_STATE.lock().unwrap();
                        for ch in text.chars() {
                            if !ch.is_control() && state.config.browser_apps.len() < 120 {
                                state.config.browser_apps.push(ch);
                            }
                        }
                        state.config.save();
                        drop(state);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            } else if page == 5 && PAUSE_SHORTCUT_INPUT_FOCUSED.load(Ordering::SeqCst) {
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let vk = wparam as usize;
                if ctrl && vk == 0x56 /* 'V' */ {
                    if let Some(text) = unsafe { crate::hook::get_clipboard_text() } {
                        let mut state = GLOBAL_STATE.lock().unwrap();
                        for ch in text.chars() {
                            if !ch.is_control() && state.config.pause_shortcut_apps.len() < 120 {
                                state.config.pause_shortcut_apps.push(ch);
                            }
                        }
                        state.config.save();
                        drop(state);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            } else if page == 6 && (MACRO_KEY_FOCUSED.load(Ordering::SeqCst) || MACRO_VAL_FOCUSED.load(Ordering::SeqCst)) {
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let vk = wparam as usize;
                let is_key_box = MACRO_KEY_FOCUSED.load(Ordering::SeqCst);
                let text_mutex = if is_key_box { &MACRO_KEY_TEXT } else { &MACRO_VAL_TEXT };
                let cursor_atom = if is_key_box { &MACRO_KEY_CURSOR } else { &MACRO_VAL_CURSOR };
                let max_len = if is_key_box { 24 } else { 80 };

                if ctrl && vk == 0x56 /* 'V' */ {
                    if let Some(text) = unsafe { crate::hook::get_clipboard_text() } {
                        let mut buf = text_mutex.lock().unwrap();
                        let mut chars: Vec<char> = buf.chars().collect();
                        let mut cur = cursor_atom.load(Ordering::SeqCst).min(chars.len());
                        for ch in text.chars() {
                            if !ch.is_control() && (!is_key_box || !ch.is_whitespace()) && chars.len() < max_len {
                                chars.insert(cur, ch);
                                cur += 1;
                            }
                        }
                        *buf = chars.into_iter().collect();
                        cursor_atom.store(cur, Ordering::SeqCst);
                        CARET_BLINK_ON.store(true, Ordering::SeqCst);
                        drop(buf);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                } else if vk == 0x25 /* VK_LEFT */ {
                    let cur = cursor_atom.load(Ordering::SeqCst);
                    if cur > 0 {
                        cursor_atom.store(cur - 1, Ordering::SeqCst);
                    }
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if vk == 0x27 /* VK_RIGHT */ {
                    let len = text_mutex.lock().unwrap().chars().count();
                    let cur = cursor_atom.load(Ordering::SeqCst);
                    if cur < len {
                        cursor_atom.store(cur + 1, Ordering::SeqCst);
                    }
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if vk == 0x24 /* VK_HOME */ {
                    cursor_atom.store(0, Ordering::SeqCst);
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if vk == 0x23 /* VK_END */ {
                    let len = text_mutex.lock().unwrap().chars().count();
                    cursor_atom.store(len, Ordering::SeqCst);
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if vk == 0x2E /* VK_DELETE */ {
                    let mut buf = text_mutex.lock().unwrap();
                    let mut chars: Vec<char> = buf.chars().collect();
                    let cur = cursor_atom.load(Ordering::SeqCst).min(chars.len());
                    if cur < chars.len() {
                        chars.remove(cur);
                        *buf = chars.into_iter().collect();
                    }
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    drop(buf);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CHAR => {
            let page = CURRENT_PAGE.load(Ordering::SeqCst);
            if page == 0 && SEARCH_FOCUSED.load(Ordering::SeqCst) {
                let ch_code = wparam as u16;
                let was_selected_all = SEARCH_SELECTED_ALL.swap(false, Ordering::SeqCst);

                if ch_code == 0x08 { // Backspace
                    let was_empty;
                    let now_empty;
                    {
                        let mut q = SEARCH_QUERY.lock().unwrap();
                        was_empty = q.is_empty();
                        if was_selected_all {
                            q.clear();
                            SEARCH_ENGINE.lock().unwrap().reset();
                        } else {
                            let (simple_telex, enabled) = {
                                let state = GLOBAL_STATE.lock().unwrap();
                                (state.config.simple_telex, state.config.enabled)
                            };
                            if enabled {
                                let mut eng = SEARCH_ENGINE.lock().unwrap();
                                eng.handle_backspace(simple_telex);
                            }
                            q.pop();
                        }
                        now_empty = q.is_empty();
                    }
                    if was_empty != now_empty {
                        SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                    SCROLL_Y.store(0, Ordering::SeqCst);
                    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x7F { // Ctrl + Backspace
                    let mut q = SEARCH_QUERY.lock().unwrap();
                    let was_empty = q.is_empty();
                    q.clear();
                    SEARCH_ENGINE.lock().unwrap().reset();
                    drop(q);
                    if !was_empty {
                        SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                    SCROLL_Y.store(0, Ordering::SeqCst);
                    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x0D || ch_code == 0x1B { // Enter or Esc
                    let was_empty = {
                        let mut q = SEARCH_QUERY.lock().unwrap();
                        let was = q.is_empty();
                        if ch_code == 0x1B {
                            q.clear();
                            SEARCH_ENGINE.lock().unwrap().reset();
                        }
                        was
                    };
                    let now_empty = SEARCH_QUERY.lock().unwrap().is_empty();
                    SEARCH_FOCUSED.store(false, Ordering::SeqCst);
                    if was_empty != now_empty {
                        SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                    SCROLL_Y.store(0, Ordering::SeqCst);
                    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code >= 32 {
                    if let Some(ch) = char::from_u32(ch_code as u32) {
                        let config = GLOBAL_STATE.lock().unwrap().config.clone();
                        let mut eng = SEARCH_ENGINE.lock().unwrap();
                        let mut q = SEARCH_QUERY.lock().unwrap();
                        let was_empty = q.is_empty();

                        if was_selected_all {
                            q.clear();
                            eng.reset();
                        }

                        if config.enabled {
                            let action = eng.process_char(ch, &config);
                            match action {
                                crate::engine::KeyAction::PassThrough => {
                                    if q.chars().count() < 40 {
                                        q.push(ch);
                                    }
                                }
                                crate::engine::KeyAction::Transform { backspaces, text } => {
                                    for _ in 0..backspaces {
                                        q.pop();
                                    }
                                    if q.chars().count() + text.chars().count() <= 40 {
                                        q.push_str(&text);
                                    }
                                }
                                crate::engine::KeyAction::TransformCaret { backspaces, text, .. } => {
                                    for _ in 0..backspaces {
                                        q.pop();
                                    }
                                    if q.chars().count() + text.chars().count() <= 40 {
                                        q.push_str(&text);
                                    }
                                }
                                crate::engine::KeyAction::Reset => {
                                    q.clear();
                                }
                                crate::engine::KeyAction::Backspace => {
                                    q.pop();
                                }
                            }
                        } else {
                            if q.chars().count() < 40 {
                                q.push(ch);
                            }
                        }

                        let now_empty = q.is_empty();
                        drop(q);
                        drop(eng);
                        if was_empty != now_empty {
                            SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                            SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                        }
                        SCROLL_Y.store(0, Ordering::SeqCst);
                        TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            } else if page == 5 && BROWSER_INPUT_FOCUSED.load(Ordering::SeqCst) {
                let ch_code = wparam as u16;
                let mut state = GLOBAL_STATE.lock().unwrap();
                if ch_code == 0x08 { // Backspace
                    state.config.browser_apps.pop();
                    state.config.save();
                    drop(state);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x0D || ch_code == 0x1B { // Enter or Esc
                    BROWSER_INPUT_FOCUSED.store(false, Ordering::SeqCst);
                    drop(state);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code >= 32 && ch_code < 127 { // Printable ASCII
                    if let Some(ch) = char::from_u32(ch_code as u32) {
                        state.config.browser_apps.push(ch);
                        state.config.save();
                        drop(state);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            } else if page == 5 && PAUSE_SHORTCUT_INPUT_FOCUSED.load(Ordering::SeqCst) {
                let ch_code = wparam as u16;
                let mut state = GLOBAL_STATE.lock().unwrap();
                if ch_code == 0x08 { // Backspace
                    state.config.pause_shortcut_apps.pop();
                    state.config.save();
                    drop(state);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x0D || ch_code == 0x1B { // Enter or Esc
                    PAUSE_SHORTCUT_INPUT_FOCUSED.store(false, Ordering::SeqCst);
                    drop(state);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code >= 32 && ch_code < 127 { // Printable ASCII
                    if let Some(ch) = char::from_u32(ch_code as u32) {
                        if state.config.pause_shortcut_apps.len() < 120 {
                            state.config.pause_shortcut_apps.push(ch);
                            state.config.save();
                        }
                        drop(state);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            } else if page == 6 && (MACRO_KEY_FOCUSED.load(Ordering::SeqCst) || MACRO_VAL_FOCUSED.load(Ordering::SeqCst)) {
                let ch_code = wparam as u16;
                let is_key_box = MACRO_KEY_FOCUSED.load(Ordering::SeqCst);
                let text_mutex = if is_key_box { &MACRO_KEY_TEXT } else { &MACRO_VAL_TEXT };
                let cursor_atom = if is_key_box { &MACRO_KEY_CURSOR } else { &MACRO_VAL_CURSOR };
                if ch_code == 0x08 {
                    let mut buf = text_mutex.lock().unwrap();
                    let mut chars: Vec<char> = buf.chars().collect();
                    let cur = cursor_atom.load(Ordering::SeqCst).min(chars.len());
                    if cur > 0 {
                        chars.remove(cur - 1);
                        *buf = chars.into_iter().collect();
                        cursor_atom.store(cur - 1, Ordering::SeqCst);
                    }
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    drop(buf);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x09 {
                    MACRO_KEY_FOCUSED.store(!is_key_box, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(is_key_box, Ordering::SeqCst);
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x0D {
                    let k = MACRO_KEY_TEXT.lock().unwrap().trim().to_string();
                    let v = MACRO_VAL_TEXT.lock().unwrap().clone();
                    if !k.is_empty() && !v.is_empty() {
                        let mut state = GLOBAL_STATE.lock().unwrap();
                        if let Some(existing) = state.config.macros.iter_mut().find(|m| m.key == k) {
                            existing.value = v;
                            existing.enabled = true;
                        } else {
                            state.config.macros.push(MacroEntry { key: k, value: v, enabled: true });
                            MACRO_ITEM_PROGRESS.lock().unwrap().push(1000);
                            MACRO_ITEM_APPEAR.lock().unwrap().push(0);
                        }
                        state.config.save();
                        MACRO_KEY_TEXT.lock().unwrap().clear();
                        MACRO_VAL_TEXT.lock().unwrap().clear();
                        MACRO_KEY_CURSOR.store(0, Ordering::SeqCst);
                        MACRO_VAL_CURSOR.store(0, Ordering::SeqCst);
                        unsafe { SetTimer(hwnd, TIMER_ID_ANIM, 16, None); }
                    }
                    MACRO_KEY_FOCUSED.store(false, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(false, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code == 0x1B {
                    MACRO_KEY_FOCUSED.store(false, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(false, Ordering::SeqCst);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                } else if ch_code >= 32 {
                    if let Some(ch) = char::from_u32(ch_code as u32) {
                        let mut buf = text_mutex.lock().unwrap();
                        let mut chars: Vec<char> = buf.chars().collect();
                        let max_len = if is_key_box { 24 } else { 80 };
                        if (!is_key_box || !ch.is_whitespace()) && chars.len() < max_len {
                            let cur = cursor_atom.load(Ordering::SeqCst).min(chars.len());
                            chars.insert(cur, ch);
                            *buf = chars.into_iter().collect();
                            cursor_atom.store(cur + 1, Ordering::SeqCst);
                        }
                        CARET_BLINK_ON.store(true, Ordering::SeqCst);
                        drop(buf);
                        InvalidateRect(hwnd, null_mut(), 0);
                        return 0;
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEWHEEL => {
            let page = CURRENT_PAGE.load(Ordering::SeqCst);
            let max_scroll = get_max_scroll_for_page(page);
            if max_scroll > 0 {
                let delta = ((wparam >> 16) & 0xFFFF) as i16;
                let current_target = TARGET_SCROLL_Y.load(Ordering::SeqCst);
                let scroll_step = 42;
                let new_target = if delta < 0 {
                    (current_target + scroll_step).min(max_scroll)
                } else {
                    (current_target - scroll_step).max(0)
                };
                TARGET_SCROLL_Y.store(new_target, Ordering::SeqCst);
                SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                InvalidateRect(hwnd, null_mut(), 0);
            }
            0
        }
        WM_CLOSE => {
            close_settings_window(hwnd);
            0
        }
        WM_DESTROY => {
            SETTINGS_HWND.store(0, Ordering::SeqCst);
            shutdown_ui_subsystems();
            let config = GLOBAL_STATE.lock().unwrap().config.clone();
            crate::apply_ram_limiter(&config);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}


fn get_max_scroll_for_page(page: u8) -> i32 {
    match page {
        0 => {
            let (has_query, count) = {
                let q = SEARCH_QUERY.lock().unwrap();
                if q.is_empty() {
                    (false, 0)
                } else {
                    (true, get_filtered_search_items(&q).len())
                }
            };
            if !has_query {
                0
            } else {
                let total_bottom = 140 + (count as i32) * 74 + 20;
                (total_bottom - 570).max(0)
            }
        }
        1 => 428,
        2 => {
            let anim_p1 = SWITCH_KEY_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease1 = 1.0 - (1.0 - anim_p1).powi(3);
            let h1 = (68.0 + 54.0 * ease1).round() as i32;

            let anim_p2 = RAM_LIMIT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease2 = 1.0 - (1.0 - anim_p2).powi(3);
            let h2 = (70.0 + 82.0 * ease2).round() as i32;

            let card2_y = 86 + h1 + 12;
            let notif_card_y = card2_y + 76 + 14 + 22;
            let card_ram_y = notif_card_y + 216 + 12;
            let total_bottom = card_ram_y + h2 + 20;
            (total_bottom - 576).max(0)
        }
        3 => {
            let cl_h = CHANGELOG_CARD_HEIGHT.load(Ordering::SeqCst).max(96);
            let total_bottom = 472 + cl_h + 24;
            (total_bottom - 584).max(0)
        }
        5 => {
            let anim_p1 = BROWSER_INPUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease1 = 1.0 - (1.0 - anim_p1).powi(3);
            let h1 = (68.0 + 64.0 * ease1).round() as i32;

            let anim_p2 = PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease2 = 1.0 - (1.0 - anim_p2).powi(3);
            let h2 = (68.0 + 64.0 * ease2).round() as i32;

            let total_bottom = 86 + h1 + 14 + h2 + 14 + 68 + 14 + 68 + 24;
            (total_bottom - 570).max(0)
        }
        6 => {
            let count = GLOBAL_STATE.lock().unwrap().config.macros.len() as i32;
            let list_h = if count == 0 { 44 } else { count * 48 };
            let total_bottom = 354 + list_h + 24;
            (total_bottom - 570).max(0)
        }
        7 => 16,
        _ => 0,
    }
}

fn get_layout_metrics(w: i32) -> (i32, i32, i32, i32, i32, i32) {
    let margin_x = 24;
    let card_w = w - (margin_x * 2);
    let card_x = margin_x;
    let card_right = card_x + card_w;
    let right_ctrl = card_right - 20;
    let left_text = card_x + 20;
    (card_x, card_w, card_right, right_ctrl, left_text, margin_x)
}

fn about_action_buttons_rect(card_x: i32, card_w: i32) -> (i32, i32, i32, i32, i32) {
    let btn_w = 200;
    let btn_gap = 10;
    let total_w = btn_w * 2 + btn_gap;
    let update_x = card_x + (card_w - total_w) / 2;
    let website_x = update_x + btn_w + btn_gap;
    (update_x, website_x, 250, btn_w, 42)
}

fn open_url_in_browser(url: &str) {
    let open = to_wide("open");
    let wide_url = to_wide(url);
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            null_mut(),
            open.as_ptr(),
            wide_url.as_ptr(),
            null_mut(),
            null_mut(),
            SW_SHOW,
        );
    }
}

fn get_hovered_item(x: i32, y: i32, client_w: i32, page: u8) -> i32 {
    // 0. Nếu đang hiện Modal Custom: Chỉ nhận diện click trên Modal
    let modal_state = crate::updater::MODAL_STATE.load(Ordering::SeqCst);
    if modal_state > 0 {
        let modal_w = 400;
        let modal_h = 230;
        let modal_x = (client_w - modal_w) / 2;
        let modal_y = (660 - modal_h) / 2;
        let btn_y = modal_y + 165;

        if modal_state == 2 || modal_state == 6 {
            // Nút trái (Để sau / Đóng): ID 51
            if x >= modal_x + 24 && x <= modal_x + 24 + 166 && y >= btn_y && y <= btn_y + 42 {
                return 51;
            }
            // Nút phải (Cập nhật ngay / Copy): ID 50
            if x >= modal_x + 210 && x <= modal_x + 210 + 166 && y >= btn_y && y <= btn_y + 42 {
                return 50;
            }
        } else if modal_state == 4 || modal_state == 5 {
            // Nút Đã hiểu: ID 50
            let btn_x = modal_x + (modal_w - 160) / 2;
            if x >= btn_x && x <= btn_x + 160 && y >= btn_y && y <= btn_y + 42 {
                return 50;
            }
        }
        return -1;
    }

    let (card_x, card_w, card_right, right_ctrl, _, _) = get_layout_metrics(client_w);

    // 1. Fixed Bottom Dock (y >= 584): 2 nút Thoát & Đóng vừa vặn, không thừa cằm
    let btn_w = (card_w - 12) / 2;
    if y >= 598 && y <= 646 {
        if x >= card_x && x <= card_x + btn_w {
            return 30; // Thoát HoyuKey
        }
        let btn2_x = card_x + btn_w + 12;
        if x >= btn2_x && x <= card_right {
            return 31; // Đóng
        }
    }
    if y >= 584 {
        return -1;
    }

    if page == 0 {
        // --- TRANG CHỦ (Hỗ trợ cuộn chuột scroll_y) ---
        let scroll_y = SCROLL_Y.load(Ordering::SeqCst);
        let y_content = y + scroll_y;

        let has_query = {
            if let std::result::Result::Ok(q) = SEARCH_QUERY.try_lock() {
                !q.is_empty()
            } else {
                false
            }
        };

        // Search Bar (y = 62..102)
        if y_content >= 62 && y_content <= 102 && x >= card_x && x <= card_right {
            if has_query && x >= card_right - 36 {
                return 101; // Nút clear 'x'
            }
            return 100; // Khung tìm kiếm
        }

        if !has_query {
            // Status Card: y = 114..182
            if x >= card_x && x <= card_right && y_content >= 114 && y_content <= 182 {
                return 10;
            }
            // TIỆN ÍCH (2 cột): y = 218..280
            let half_w = (card_w - 10) / 2;
            let right_tile_x = card_x + half_w + 10;
            if y_content >= 218 && y_content <= 280 {
                if x >= card_x && x <= card_x + half_w {
                    return 16; // Gõ tắt
                }
                if x >= right_tile_x && x <= card_right {
                    return 17; // Chuyển mã
                }
            }
            // CÀI ĐẶT (Grouped card 4 hàng × 62px): y = 316..564
            if x >= card_x && x <= card_right && y_content >= 316 && y_content < 564 {
                let row = (y_content - 316) / 62;
                return match row {
                    0 => 11, // Gõ tiếng Việt
                    1 => 12, // Hệ thống & Phím tắt
                    2 => 15, // Nâng cao
                    3 => 13, // Giới thiệu & Cập nhật
                    _ => -1,
                };
            }
        } else {
            let query = {
                if let std::result::Result::Ok(q) = SEARCH_QUERY.try_lock() {
                    q.clone()
                } else {
                    String::new()
                }
            };
            let results = get_filtered_search_items(&query);
            if y_content >= 140 {
                let idx = ((y_content - 140) / 74) as usize;
                let card_top = 140 + idx as i32 * 74;
                if idx < results.len() && y_content <= card_top + 62 && x >= card_x && x <= card_right {
                    return 1000 + idx as i32;
                }
            }
        }
    } else {
        // --- CÁC TRANG CON ---
        // Nút Back tròn ở đầu: (card_x, 20) kích thước 40x40 (Cố định, không cuộn)
        if x >= card_x && x <= card_x + 40 && y >= 20 && y <= 60 {
            return 20;
        }
        if y < 70 {
            return -1;
        }

        let scroll_y = SCROLL_Y.load(Ordering::SeqCst);
        let y_content = y + scroll_y;

        if page == 1 {
            // Cài đặt đánh máy:
            let tab_x = right_ctrl - 200;
            if x >= tab_x && x <= right_ctrl && y_content >= 95 && y_content <= 145 {
                return 40;
            }
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 180 && y_content <= 224 {
                    return 41;
                }
                if y_content >= 252 && y_content <= 296 {
                    return 42;
                }
                if y_content >= 324 && y_content <= 368 {
                    return 43;
                }
                if y_content >= 396 && y_content <= 440 {
                    return 44;
                }
                if y_content >= 468 && y_content <= 512 {
                    return 45;
                }
                if y_content >= 540 && y_content <= 584 {
                    let state = GLOBAL_STATE.lock().unwrap();
                    if state.config.input_method == InputMethod::Telex {
                        return 47;
                    }
                }
            }
            if x >= card_x + 20 && x <= right_ctrl && y_content >= 678 && y_content <= 724 {
                return 48;
            }
            // Card 4: Hỗ trợ viết (gộp vào Gõ tiếng Việt, y = 774..988)
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 784 && y_content <= 828 {
                    return 61;
                }
                if y_content >= 856 && y_content <= 900 {
                    return 62;
                }
                if y_content >= 928 && y_content <= 972 {
                    return 63;
                }
            }
        } else if page == 2 {
            // Hệ thống & Phím tắt:
            let anim_sw = SWITCH_KEY_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease_sw = 1.0 - (1.0 - anim_sw).powi(3);
            let card1_h = (68.0 + 54.0 * ease_sw).round() as i32;
            let card2_y = 86 + card1_h + 12;
            let notif_card_y = card2_y + 76 + 14 + 22;
            let card_ram_y = notif_card_y + 216 + 12;

            // Switch for Card 1 (Phím tắt chuyển đổi): ID 40
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                return 40;
            }

            let sw_tab_x = card_x + 20;
            let sw_total_w = card_w - 40;
            if ease_sw > 0.2 && x >= sw_tab_x && x <= sw_tab_x + sw_total_w && y_content >= 150 && y_content <= 194 {
                return 46;
            }

            // Card 2: Khởi động cùng Windows
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card2_y + 14 && y_content <= card2_y + 54 {
                return 47;
            }

            // Card Thông báo & Âm thanh
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= notif_card_y + 14 && y_content <= notif_card_y + 54 {
                    return 49; // Thông báo khởi động
                }
                if y_content >= notif_card_y + 86 && y_content <= notif_card_y + 126 {
                    return 50; // Thông báo chuyển ngôn ngữ
                }
                if y_content >= notif_card_y + 158 && y_content <= notif_card_y + 198 {
                    return 52; // Âm thanh khi chuyển ngôn ngữ
                }
            }

            // Card RAM
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card_ram_y + 14 && y_content <= card_ram_y + 54 {
                return 48; // Điều chỉnh RAM chạy nền
            }

            let anim_p = RAM_LIMIT_ANIM.load(Ordering::SeqCst);
            if anim_p > 200 {
                let pill_y = card_ram_y + 72 + 30 + 8;
                let pill_h = 32;
                if y_content >= pill_y && y_content <= pill_y + pill_h {
                    let total_w = card_w - 40;
                    let btn_w = (total_w - 18) / 4;
                    for idx in 0..4 {
                        let bx = (card_x + 20) + idx as i32 * (btn_w + 6);
                        if x >= bx && x <= bx + btn_w {
                            return 481 + idx as i32;
                        }
                    }
                }
            }
        } else if page == 3 {
            // Giới thiệu: Nút Kiểm tra cập nhật & Website chính thức
            let (btn_update_x, btn_web_x, btn_y, btn_w, btn_h) = about_action_buttons_rect(card_x, card_w);
            if y_content >= btn_y && y_content <= btn_y + btn_h {
                if x >= btn_update_x && x <= btn_update_x + btn_w {
                    return 25;
                }
                if x >= btn_web_x && x <= btn_web_x + btn_w {
                    return 28;
                }
            }
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 326 && y_content <= 370 {
                    return 26; // Cập nhật cả bản thử nghiệm
                }
                if y_content >= 398 && y_content <= 442 {
                    return 27; // Tự động kiểm tra cập nhật
                }
            }
        } else if page == 4 {
            // Hỗ trợ viết:
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 96 && y_content <= 140 {
                    return 61;
                }
                if y_content >= 170 && y_content <= 214 {
                    return 62;
                }
                if y_content >= 244 && y_content <= 288 {
                    return 63;
                }
            }
        } else if page == 5 {
            // Nâng cao:
            let (sw_key_enabled, _) = {
                let state = GLOBAL_STATE.lock().unwrap();
                (state.config.switch_key_enabled, state.config.pause_shortcut)
            };

            // Card 1 switch: Tương thích trình duyệt
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                return 71;
            }
            let input_anim = BROWSER_INPUT_ANIM.load(Ordering::SeqCst);
            if input_anim > 200 {
                let box_x = card_x + 20;
                let box_w = card_w - 40;
                let box_y = 158;
                let box_h = 42;
                if x >= box_x && x <= box_x + box_w && y_content >= box_y && y_content <= box_y + box_h {
                    return 72;
                }
            }

            let anim1_p = BROWSER_INPUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim1_ease = 1.0 - (1.0 - anim1_p).powi(3);
            let card1_h = (68.0 + 64.0 * anim1_ease).round() as i32;
            let card2_y = 86 + card1_h + 14;

            // Card 2 switch: Tắt phím tắt tạm thời (chỉ hover nếu switch_key_enabled)
            if sw_key_enabled && x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card2_y + 10 && y_content <= card2_y + 54 {
                return 73;
            }

            let input2_anim = PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst);
            if sw_key_enabled && input2_anim > 200 {
                let box_x = card_x + 20;
                let box_w = card_w - 40;
                let box_y = card2_y + 72;
                let box_h = 42;
                if x >= box_x && x <= box_x + box_w && y_content >= box_y && y_content <= box_y + box_h {
                    return 74;
                }
            }

            let anim2_p = PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim2_ease = 1.0 - (1.0 - anim2_p).powi(3);
            let card2_h = (68.0 + 64.0 * anim2_ease).round() as i32;
            let card3_y = card2_y + card2_h + 14;

            // Card 3 switch: Ghi nhớ trạng thái theo ứng dụng
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card3_y + 10 && y_content <= card3_y + 54 {
                return 75;
            }
            // Card 4 switch: Chế độ nerd
            let card4_y = card3_y + 68 + 14;
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card4_y + 10 && y_content <= card4_y + 54 {
                return 76;
            }
        } else if page == 6 {
            // Card 1: Bật gõ tắt (y = 86..158)
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                return 49;
            }
            // Card 2: Ô nhập (y = 248..288)
            if y_content >= 248 && y_content <= 288 {
                let left_text = card_x + 20;
                if x >= left_text && x <= left_text + 120 {
                    return 77; // IDC_IBEAM
                }
                if x >= left_text + 128 && x <= right_ctrl - 76 {
                    return 78; // IDC_IBEAM
                }
                if x >= right_ctrl - 68 && x <= right_ctrl {
                    return 52; // Nút Thêm (IDC_HAND)
                }
            }
            // Card 3: Danh sách từ viết tắt (y = 354..)
            let count = GLOBAL_STATE.lock().unwrap().config.macros.len();
            for i in 0..count {
                let row_y = 354 + (i as i32) * 48;
                if y_content >= row_y && y_content <= row_y + 40 {
                    if x >= right_ctrl - 88 && x <= right_ctrl - 36 {
                        return 200 + (i as i32); // IDC_HAND
                    }
                    if x >= right_ctrl - 30 && x <= right_ctrl {
                        return 400 + (i as i32); // IDC_HAND
                    }
                }
            }
        } else if page == 7 {
            let left_text = card_x + 20;
            let inner_w = card_w - 40;
            // Card 1: Bảng mã nguồn (y = 98..134) & đích (y = 144..180)
            let seg_w = 276;
            let seg_x = right_ctrl - seg_w;
            let seg_item = seg_w / 3;
            if y_content >= 98 && y_content <= 134 && x >= seg_x && x <= right_ctrl {
                let idx = ((x - seg_x) / seg_item).clamp(0, 2);
                return 80 + idx;
            }
            if y_content >= 144 && y_content <= 180 && x >= seg_x && x <= right_ctrl {
                let idx = ((x - seg_x) / seg_item).clamp(0, 2);
                return 83 + idx;
            }
            // Nút Đảo bảng mã (y = 192..226)
            if y_content >= 192 && y_content <= 226 && x >= left_text && x <= right_ctrl {
                return 86;
            }
            // Card 2: Tùy chọn xử lý 4 nút bật/tắt kết hợp (y = 294..330)
            if y_content >= 294 && y_content <= 330 && x >= left_text && x <= right_ctrl {
                let btn_w = (inner_w - 18) / 4;
                for i in 0..4 {
                    let bx = left_text + i * (btn_w + 6);
                    if x >= bx && x <= bx + btn_w {
                        return 87 + i;
                    }
                }
            }
            // Card 3: Công tắc Phím tắt Ctrl+Shift+F6 (y = 372..414)
            if y_content >= 372 && y_content <= 414 && x >= right_ctrl - 52 && x <= right_ctrl {
                return 92;
            }
            // Card 4: Nút Chuyển mã Clipboard ngay (y = 454..494)
            if y_content >= 454 && y_content <= 494 && x >= left_text && x <= right_ctrl {
                return 93;
            }
            // Card 4: Nút Chuyển mã file .txt (y = 504..540)
            if y_content >= 504 && y_content <= 540 && x >= left_text && x <= right_ctrl {
                return 94;
            }
        }
    }

    -1
}

fn handle_mouse_click(hwnd: HWND, x: i32, y: i32, client_w: i32) {
    // 0. Nếu đang hiện Modal Custom: Bắt sự kiện click nút Modal
    let modal_state = crate::updater::MODAL_STATE.load(Ordering::SeqCst);
    if modal_state > 0 {
        let modal_w = 400;
        let modal_h = 230;
        let modal_x = (client_w - modal_w) / 2;
        let modal_y = (660 - modal_h) / 2;
        let btn_y = modal_y + 165;

        if modal_state == 2 {
            // Click Nút Để sau:
            if x >= modal_x + 24 && x <= modal_x + 24 + 166 && y >= btn_y && y <= btn_y + 42 {
                crate::updater::close_modal(hwnd);
                return;
            }
            // Click Nút Cập nhật ngay:
            if x >= modal_x + 210 && x <= modal_x + 210 + 166 && y >= btn_y && y <= btn_y + 42 {
                crate::updater::start_downloading_update(hwnd);
                return;
            }
        } else if modal_state == 6 {
            // Click Nút Đóng:
            if x >= modal_x + 24 && x <= modal_x + 24 + 166 && y >= btn_y && y <= btn_y + 42 {
                CRASH_COPIED.store(false, Ordering::SeqCst);
                crate::updater::close_modal(hwnd);
                return;
            }
            // Click Nút Copy:
            if x >= modal_x + 210 && x <= modal_x + 210 + 166 && y >= btn_y && y <= btn_y + 42 {
                let log = CRASH_LOG_TEXT.lock().unwrap().clone();
                unsafe {
                    crate::hook::set_clipboard_text(&log);
                }
                CRASH_COPIED.store(true, Ordering::SeqCst);
                unsafe { InvalidateRect(hwnd, null_mut(), 0); }
                return;
            }
        } else if modal_state == 4 || modal_state == 5 {
            let btn_x = modal_x + (modal_w - 160) / 2;
            if x >= btn_x && x <= btn_x + 160 && y >= btn_y && y <= btn_y + 42 {
                crate::updater::close_modal(hwnd);
                return;
            }
        }
        return;
    }

    let (card_x, card_w, card_right, right_ctrl, _, _) = get_layout_metrics(client_w);
    let page = CURRENT_PAGE.load(Ordering::SeqCst);

    // 1. Nút Thoát và Đóng (Fixed Bottom Dock ở mọi trang, vừa vặn không thừa cằm)
    let btn_w = (card_w - 12) / 2;
    if y >= 598 && y <= 646 {
        if x >= card_x && x <= card_x + btn_w {
            unsafe {
                PostQuitMessage(0);
            }
            return;
        }
        let btn2_x = card_x + btn_w + 12;
        if x >= btn2_x && x <= card_right {
            close_settings_window(hwnd);
            return;
        }
    }
    if y >= 584 {
        return;
    }

    if TRANSITION_PROGRESS.load(Ordering::SeqCst) < 1000 {
        return;
    }

    if page == 0 {
        let scroll_y = SCROLL_Y.load(Ordering::SeqCst);
        let y_content = y + scroll_y;

        let has_query = {
            let q = SEARCH_QUERY.lock().unwrap();
            !q.is_empty()
        };

        // 1. Kiểm tra thanh search (y = 62..102)
        if y_content >= 62 && y_content <= 102 && x >= card_x && x <= card_right {
            if has_query && x >= card_right - 36 {
                let mut q = SEARCH_QUERY.lock().unwrap();
                q.clear();
                SEARCH_ENGINE.lock().unwrap().reset();
                SEARCH_SELECTED_ALL.store(false, Ordering::SeqCst);
                drop(q);
                SEARCH_FOCUSED.store(true, Ordering::SeqCst);
                SEARCH_ANIM_PROGRESS.store(0, Ordering::SeqCst);
                SCROLL_Y.store(0, Ordering::SeqCst);
                TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
                unsafe {
                    SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    SetTimer(hwnd, TIMER_ID_CARET, 530, None);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                return;
            } else {
                SEARCH_FOCUSED.store(true, Ordering::SeqCst);
                SEARCH_SELECTED_ALL.store(false, Ordering::SeqCst);
                unsafe {
                    SetTimer(hwnd, TIMER_ID_CARET, 530, None);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                return;
            }
        }

        if !has_query {
            // --- XỬ LÝ TRANG CHỦ MẶC ĐỊNH ---
            if x >= card_x && x <= card_right && y_content >= 114 && y_content <= 182 {
                crate::hook::toggle_vietnamese_mode();
                unsafe {
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                return;
            }

            // TIỆN ÍCH (2 cột): Gõ tắt | Chuyển mã
            let half_w = (card_w - 10) / 2;
            let right_tile_x = card_x + half_w + 10;
            if y_content >= 218 && y_content <= 280 {
                if x >= card_x && x <= card_x + half_w {
                    start_page_transition(hwnd, 6, 1);
                    return;
                }
                if x >= right_tile_x && x <= card_right {
                    start_page_transition(hwnd, 7, 1);
                    return;
                }
            }

            // CÀI ĐẶT (Grouped card 4 hàng × 62px): y = 316..564
            if x >= card_x && x <= card_right && y_content >= 316 && y_content < 564 {
                let target = match (y_content - 316) / 62 {
                    0 => Some(1), // Gõ tiếng Việt
                    1 => Some(2), // Hệ thống & Phím tắt
                    2 => Some(5), // Nâng cao
                    3 => Some(3), // Giới thiệu & Cập nhật
                    _ => None,
                };
                if let Some(p) = target {
                    start_page_transition(hwnd, p, 1);
                    return;
                }
            }
        } else {
            // --- XỬ LÝ CLICK CÁC MỤC KẾT QUẢ TÌM KIẾM ---
            let query = {
                let q = SEARCH_QUERY.lock().unwrap();
                q.clone()
            };
            let results = get_filtered_search_items(&query);
            if y_content >= 140 {
                let idx = ((y_content - 140) / 74) as usize;
                let card_top = 140 + idx as i32 * 74;
                if idx < results.len() && y_content <= card_top + 62 && x >= card_x && x <= card_right {
                    handle_search_item_click(results[idx].id, hwnd);
                    return;
                }
            }
        }

        // Bỏ focus thanh search nếu click ra ngoài
        if SEARCH_FOCUSED.swap(false, Ordering::SeqCst) {
            SEARCH_SELECTED_ALL.store(false, Ordering::SeqCst);
            unsafe {
                KillTimer(hwnd, TIMER_ID_CARET);
                InvalidateRect(hwnd, null_mut(), 0);
            }
        }
    } else {
        // --- XỬ LÝ CÁC TRANG CON ---
        // Nút Back tròn cố định ở (card_x, 20)
        if x >= card_x && x <= card_x + 40 && y >= 20 && y <= 60 {
            start_page_transition(hwnd, 0, -1);
            return;
        }
        if y < 70 {
            return;
        }

        let scroll_y = SCROLL_Y.load(Ordering::SeqCst);
        let y_content = y + scroll_y;

        let mut state = GLOBAL_STATE.lock().unwrap();
        let mut changed = false;

        if page == 1 {
            let tab_x = right_ctrl - 200;
            if y_content >= 95 && y_content <= 145 {
                if x >= tab_x && x <= tab_x + 96 {
                    if state.config.input_method != InputMethod::Telex {
                        state.config.input_method = InputMethod::Telex;
                        changed = true;
                    }
                } else if x >= tab_x + 104 && x <= right_ctrl {
                    if state.config.input_method != InputMethod::Vni {
                        state.config.input_method = InputMethod::Vni;
                        state.config.simple_telex = false;
                        changed = true;
                    }
                }
            }

            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 180 && y_content <= 224 {
                    state.config.modern_tone = !state.config.modern_tone;
                    changed = true;
                } else if y_content >= 252 && y_content <= 296 {
                    state.config.free_marking = !state.config.free_marking;
                    changed = true;
                } else if y_content >= 324 && y_content <= 368 {
                    state.config.modify_tone_in_word = !state.config.modify_tone_in_word;
                    changed = true;
                } else if y_content >= 396 && y_content <= 440 {
                    state.config.smart_english = !state.config.smart_english;
                    changed = true;
                } else if y_content >= 468 && y_content <= 512 {
                    state.config.auto_restore = !state.config.auto_restore;
                    changed = true;
                } else if y_content >= 540 && y_content <= 584 {
                    if state.config.input_method == InputMethod::Telex {
                        state.config.simple_telex = !state.config.simple_telex;
                        changed = true;
                    }

                }
            }
            let left_text = card_x + 20;
            let cs_total_w = card_w - 40;
            let cs_tab_w = (cs_total_w - 8) / 3;
            if y_content >= 678 && y_content <= 724 && x >= left_text && x <= left_text + cs_total_w {
                let rel_x = x - (left_text + 4);
                if rel_x < cs_tab_w {
                    if state.config.charset != Charset::Unicode {
                        state.config.charset = Charset::Unicode;
                        changed = true;
                    }
                } else if rel_x < cs_tab_w * 2 {
                    if state.config.charset != Charset::Tcvn3 {
                        state.config.charset = Charset::Tcvn3;
                        changed = true;
                    }
                } else if state.config.charset != Charset::VniWindows {
                    state.config.charset = Charset::VniWindows;
                    changed = true;
                }
            }
            // Card 4: Hỗ trợ viết (gộp vào Gõ tiếng Việt)
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 784 && y_content <= 828 {
                    state.config.auto_caps_line = !state.config.auto_caps_line;
                    changed = true;
                } else if y_content >= 856 && y_content <= 900 {
                    state.config.auto_caps_sentence = !state.config.auto_caps_sentence;
                    changed = true;
                } else if y_content >= 928 && y_content <= 972 {
                    state.config.auto_period_enter = !state.config.auto_period_enter;
                    changed = true;
                }
            }
        } else if page == 2 {
            let anim_sw = SWITCH_KEY_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease_sw = 1.0 - (1.0 - anim_sw).powi(3);
            let card1_h = (68.0 + 54.0 * ease_sw).round() as i32;
            let card2_y = 86 + card1_h + 12;
            let notif_card_y = card2_y + 76 + 14 + 22;
            let card_ram_y = notif_card_y + 216 + 12;

            // 1. Công tắc Bật/Tắt phím tắt chuyển đổi (y = 96..140)
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                let new_val = !state.config.switch_key_enabled;
                state.config.switch_key_enabled = new_val;
                if !new_val {
                    state.config.pause_shortcut = false;
                    PAUSE_SHORTCUT_PROGRESS.store(0, Ordering::SeqCst);
                    PAUSE_SHORTCUT_ANIM.store(0, Ordering::SeqCst);
                }
                changed = true;
            } else if ease_sw > 0.2 && y_content >= 150 && y_content <= 194 {
                let sw_tab_x = card_x + 20;
                let sw_total_w = card_w - 40;
                let sw_tab_w = (sw_total_w - 8) / 2;
                if x >= sw_tab_x && x <= sw_tab_x + sw_tab_w + 4 {
                    if state.config.switch_key != SwitchKey::CtrlShift {
                        state.config.switch_key = SwitchKey::CtrlShift;
                        changed = true;
                    }
                } else if x >= sw_tab_x + sw_tab_w + 4 && x <= sw_tab_x + sw_total_w {
                    if state.config.switch_key != SwitchKey::AltZ {
                        state.config.switch_key = SwitchKey::AltZ;
                        changed = true;
                    }
                }
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card2_y + 14 && y_content <= card2_y + 54 {
                let new_val = !state.config.start_with_windows;
                state.config.start_with_windows = new_val;
                crate::autostart::set_autostart(new_val);
                changed = true;
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= notif_card_y + 14 && y_content <= notif_card_y + 54 {
                state.config.notify_on_startup = !state.config.notify_on_startup;
                changed = true;
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= notif_card_y + 86 && y_content <= notif_card_y + 126 {
                state.config.notify_on_toggle = !state.config.notify_on_toggle;
                changed = true;
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= notif_card_y + 158 && y_content <= notif_card_y + 198 {
                state.config.beep_on_toggle = !state.config.beep_on_toggle;
                changed = true;
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card_ram_y + 14 && y_content <= card_ram_y + 54 {
                state.config.limit_ram = !state.config.limit_ram;
                crate::apply_ram_limiter(&state.config);
                changed = true;
            } else {
                let anim_p = RAM_LIMIT_ANIM.load(Ordering::SeqCst);
                if anim_p > 200 {
                    let pill_y = card_ram_y + 72 + 30 + 8;
                    let pill_h = 32;
                    if y_content >= pill_y && y_content <= pill_y + pill_h {
                        let total_w = card_w - 40;
                        let btn_w = (total_w - 18) / 4;
                        let presets = [0, 1, 2, 4];
                        for (idx, &mb) in presets.iter().enumerate() {
                            let bx = (card_x + 20) + idx as i32 * (btn_w + 6);
                            if x >= bx && x <= bx + btn_w {
                                if state.config.max_ram_mb != mb {
                                    state.config.max_ram_mb = mb;
                                    crate::apply_ram_limiter(&state.config);
                                    changed = true;
                                }
                                break;
                            }
                        }
                    }
                }
            }
        } else if page == 3 {
            // Nút Kiểm tra cập nhật & Website chính thức
            let (btn_update_x, btn_web_x, btn_y, btn_w, btn_h) = about_action_buttons_rect(card_x, card_w);
            if y_content >= btn_y && y_content <= btn_y + btn_h {
                if x >= btn_update_x && x <= btn_update_x + btn_w {
                    drop(state);
                    crate::updater::start_checking_update(hwnd);
                    return;
                }
                if x >= btn_web_x && x <= btn_web_x + btn_w {
                    drop(state);
                    open_url_in_browser(OFFICIAL_WEBSITE_URL);
                    return;
                }
            }
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 326 && y_content <= 370 {
                    state.config.update_prerelease = !state.config.update_prerelease;
                    changed = true;
                } else if y_content >= 398 && y_content <= 442 {
                    state.config.auto_check_updates = !state.config.auto_check_updates;
                    changed = true;
                }
            }
        } else if page == 4 {
            // Hỗ trợ viết
            if x >= right_ctrl - 52 && x <= right_ctrl {
                if y_content >= 96 && y_content <= 140 {
                    state.config.auto_caps_line = !state.config.auto_caps_line;
                    changed = true;
                } else if y_content >= 170 && y_content <= 214 {
                    state.config.auto_caps_sentence = !state.config.auto_caps_sentence;
                    changed = true;
                } else if y_content >= 244 && y_content <= 288 {
                    state.config.auto_period_enter = !state.config.auto_period_enter;
                    changed = true;
                }
            }
        } else if page == 5 {
            let anim1_p = BROWSER_INPUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim1_ease = 1.0 - (1.0 - anim1_p).powi(3);
            let card1_h = (68.0 + 64.0 * anim1_ease).round() as i32;
            let card2_y = 86 + card1_h + 14;

            let anim2_p = PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim2_ease = 1.0 - (1.0 - anim2_p).powi(3);
            let card2_h = (68.0 + 64.0 * anim2_ease).round() as i32;
            let card3_y = card2_y + card2_h + 14;

            let box_x = card_x + 20;
            let box_w = card_w - 40;

            let mut clicked_browser_box = false;
            let mut clicked_pause_box = false;

            // Card 1 switch: Tương thích trình duyệt
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                state.config.browser_compatibility = !state.config.browser_compatibility;
                changed = true;
            } else if BROWSER_INPUT_ANIM.load(Ordering::SeqCst) > 200 && x >= box_x && x <= box_x + box_w && y_content >= 158 && y_content <= 200 {
                BROWSER_INPUT_FOCUSED.store(true, Ordering::SeqCst);
                clicked_browser_box = true;
                unsafe { InvalidateRect(hwnd, null_mut(), 0); }
            } else if state.config.switch_key_enabled && x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card2_y + 10 && y_content <= card2_y + 54 {
                // Card 2 switch: Tắt phím tắt tạm thời (chỉ cho phép click khi switch_key_enabled)
                state.config.pause_shortcut = !state.config.pause_shortcut;
                changed = true;
            } else if state.config.switch_key_enabled && PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst) > 200 && x >= box_x && x <= box_x + box_w && y_content >= card2_y + 72 && y_content <= card2_y + 114 {
                // Card 2 input box
                PAUSE_SHORTCUT_INPUT_FOCUSED.store(true, Ordering::SeqCst);
                clicked_pause_box = true;
                unsafe { InvalidateRect(hwnd, null_mut(), 0); }
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card3_y + 10 && y_content <= card3_y + 54 {
                // Card 3 switch: Ghi nhớ trạng thái theo ứng dụng
                state.config.remember_app_state = !state.config.remember_app_state;
                changed = true;
            } else if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= card3_y + 68 + 14 + 10 && y_content <= card3_y + 68 + 14 + 54 {
                // Card 4 switch: Chế độ nerd
                state.config.nerd_mode = !state.config.nerd_mode;
                crate::NERD_MODE_ENABLED.store(state.config.nerd_mode, Ordering::Relaxed);
                changed = true;
            }

            if !clicked_browser_box {
                if BROWSER_INPUT_FOCUSED.swap(false, Ordering::SeqCst) {
                    unsafe { InvalidateRect(hwnd, null_mut(), 0); }
                }
            }
            if !clicked_pause_box {
                if PAUSE_SHORTCUT_INPUT_FOCUSED.swap(false, Ordering::SeqCst) {
                    unsafe { InvalidateRect(hwnd, null_mut(), 0); }
                }
            }
        } else if page == 6 {
            let left_text = card_x + 20;
            if x >= right_ctrl - 52 && x <= right_ctrl && y_content >= 96 && y_content <= 140 {
                state.config.macro_enabled = !state.config.macro_enabled;
                changed = true;
            } else if y_content >= 248 && y_content <= 288 {
                if x >= left_text && x <= left_text + 120 {
                    MACRO_KEY_FOCUSED.store(true, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(false, Ordering::SeqCst);
                    let len = MACRO_KEY_TEXT.lock().unwrap().chars().count();
                    MACRO_KEY_CURSOR.store(len, Ordering::SeqCst);
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    drop(state);
                    unsafe {
                        SetTimer(hwnd, TIMER_ID_CARET, 500, None);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                    return;
                } else if x >= left_text + 128 && x <= right_ctrl - 76 {
                    MACRO_KEY_FOCUSED.store(false, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(true, Ordering::SeqCst);
                    let len = MACRO_VAL_TEXT.lock().unwrap().chars().count();
                    MACRO_VAL_CURSOR.store(len, Ordering::SeqCst);
                    CARET_BLINK_ON.store(true, Ordering::SeqCst);
                    drop(state);
                    unsafe {
                        SetTimer(hwnd, TIMER_ID_CARET, 500, None);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                    return;
                } else if x >= right_ctrl - 68 && x <= right_ctrl {
                    let k = MACRO_KEY_TEXT.lock().unwrap().trim().to_string();
                    let v = MACRO_VAL_TEXT.lock().unwrap().clone();
                    if !k.is_empty() && !v.is_empty() {
                        if let Some(existing) = state.config.macros.iter_mut().find(|m| m.key == k) {
                            existing.value = v;
                            existing.enabled = true;
                        } else {
                            state.config.macros.push(MacroEntry { key: k, value: v, enabled: true });
                            MACRO_ITEM_PROGRESS.lock().unwrap().push(1000);
                            MACRO_ITEM_APPEAR.lock().unwrap().push(0);
                        }
                        MACRO_KEY_TEXT.lock().unwrap().clear();
                        MACRO_VAL_TEXT.lock().unwrap().clear();
                        MACRO_KEY_CURSOR.store(0, Ordering::SeqCst);
                        MACRO_VAL_CURSOR.store(0, Ordering::SeqCst);
                        changed = true;
                    }
                    MACRO_KEY_FOCUSED.store(false, Ordering::SeqCst);
                    MACRO_VAL_FOCUSED.store(false, Ordering::SeqCst);
                }
            } else {
                MACRO_KEY_FOCUSED.store(false, Ordering::SeqCst);
                MACRO_VAL_FOCUSED.store(false, Ordering::SeqCst);
                let mut remove_idx: Option<usize> = None;
                for i in 0..state.config.macros.len() {
                    let row_y = 354 + (i as i32) * 48;
                    if y_content >= row_y && y_content <= row_y + 40 {
                        if x >= right_ctrl - 88 && x <= right_ctrl - 36 {
                            state.config.macros[i].enabled = !state.config.macros[i].enabled;
                            changed = true;
                            break;
                        } else if x >= right_ctrl - 30 && x <= right_ctrl {
                            remove_idx = Some(i);
                            break;
                        }
                    }
                }
                if let Some(idx) = remove_idx {
                    state.config.macros.remove(idx);
                    let mut item_prog = MACRO_ITEM_PROGRESS.lock().unwrap();
                    if idx < item_prog.len() {
                        item_prog.remove(idx);
                    }
                    let mut item_app = MACRO_ITEM_APPEAR.lock().unwrap();
                    if idx < item_app.len() {
                        item_app.remove(idx);
                    }
                    changed = true;
                }
            }
        } else if page == 7 {
            let left_text = card_x + 20;
            let inner_w = card_w - 40;
            let seg_w = 276;
            let seg_x = right_ctrl - seg_w;
            let seg_item = seg_w / 3;
            let charsets = [Charset::Unicode, Charset::Tcvn3, Charset::VniWindows];

            if y_content >= 98 && y_content <= 134 && x >= seg_x && x <= right_ctrl {
                let idx = ((x - seg_x) / seg_item).clamp(0, 2) as usize;
                state.config.toolkit_src_charset = charsets[idx];
                changed = true;
            } else if y_content >= 144 && y_content <= 180 && x >= seg_x && x <= right_ctrl {
                let idx = ((x - seg_x) / seg_item).clamp(0, 2) as usize;
                state.config.toolkit_dst_charset = charsets[idx];
                changed = true;
            } else if y_content >= 192 && y_content <= 226 && x >= left_text && x <= right_ctrl {
                let cfg = &mut state.config;
                std::mem::swap(&mut cfg.toolkit_src_charset, &mut cfg.toolkit_dst_charset);
                changed = true;
            } else if y_content >= 294 && y_content <= 330 && x >= left_text && x <= right_ctrl {
                let btn_w = (inner_w - 18) / 4;
                for i in 0..4 {
                    let bx = left_text + i * (btn_w + 6);
                    if x >= bx && x <= bx + btn_w {
                        match i {
                            0 => {
                                state.config.toolkit_case_mode =
                                    if state.config.toolkit_case_mode == CaseMode::Upper {
                                        CaseMode::Keep
                                    } else {
                                        CaseMode::Upper
                                    };
                            }
                            1 => {
                                state.config.toolkit_case_mode =
                                    if state.config.toolkit_case_mode == CaseMode::Lower {
                                        CaseMode::Keep
                                    } else {
                                        CaseMode::Lower
                                    };
                            }
                            2 => {
                                state.config.toolkit_case_mode =
                                    if state.config.toolkit_case_mode == CaseMode::Title {
                                        CaseMode::Keep
                                    } else {
                                        CaseMode::Title
                                    };
                            }
                            _ => {
                                state.config.toolkit_strip_marks = !state.config.toolkit_strip_marks;
                            }
                        }
                        changed = true;
                        break;
                    }
                }
            } else if y_content >= 372 && y_content <= 414 && x >= right_ctrl - 52 && x <= right_ctrl {
                state.config.toolkit_shortcut_enabled = !state.config.toolkit_shortcut_enabled;
                changed = true;
            } else if y_content >= 454 && y_content <= 494 && x >= left_text && x <= right_ctrl {
                drop(state);
                let msg = match crate::hook::run_toolkit_clipboard_convert() {
                    std::result::Result::Ok(s) => format!("✓ {}", s),
                    Err(e) => format!("! {}", e),
                };
                *TOOLKIT_STATUS_TEXT.lock().unwrap() = msg;
                unsafe {
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                return;
            } else if y_content >= 504 && y_content <= 540 && x >= left_text && x <= right_ctrl {
                let opts = state.config.toolkit_options();
                drop(state);
                let msg = convert_txt_file_via_dialog(hwnd, opts);
                if let Some(m) = msg {
                    *TOOLKIT_STATUS_TEXT.lock().unwrap() = m;
                    unsafe {
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                }
                return;
            }
        }

        if changed {
            state.config.save();
            let main_hwnd = state.main_hwnd;
            drop(state);
            unsafe {
                SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                InvalidateRect(hwnd, null_mut(), 0);
                if main_hwnd != 0 {
                    PostMessageW(main_hwnd as HWND, WM_APP_UPDATE_TRAY, 0, 0);
                }
            }
        }
    }
}

fn start_page_transition(hwnd: HWND, target_page: u8, direction: i32) {
    HOVER_ITEM.store(-1, Ordering::SeqCst);
    SCROLL_Y.store(0, Ordering::SeqCst);
    TARGET_SCROLL_Y.store(0, Ordering::SeqCst);
    if target_page == 3 {
        crate::updater::ensure_changelog_loaded(hwnd);
    }
    TARGET_PAGE.store(target_page, Ordering::SeqCst);
    TRANSITION_DIR.store(direction, Ordering::SeqCst);
    TRANSITION_PROGRESS.store(0, Ordering::SeqCst);
    unsafe {
        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

#[derive(Clone, Copy)]
struct CachedFonts {
    family: *mut GpFontFamily,
    font_title: *mut GpFont,
    font_sub_title: *mut GpFont,
    font_modal_title: *mut GpFont,
    font_bold: *mut GpFont,
    font_desc: *mut GpFont,
    font_section: *mut GpFont,
    font_tab: *mut GpFont,
    font_btn: *mut GpFont,
}

unsafe impl Send for CachedFonts {}
unsafe impl Sync for CachedFonts {}

static CACHED_FONTS: Mutex<Option<CachedFonts>> = Mutex::new(None);

unsafe fn get_cached_fonts() -> CachedFonts {
    let mut lock = CACHED_FONTS.lock().unwrap();
    if let Some(fonts) = *lock {
        return fonts;
    }

    let mut family: *mut GpFontFamily = null_mut();
    let family_name = to_wide("Google Sans");
    GdipCreateFontFamilyFromName(family_name.as_ptr(), null_mut(), &mut family);
    if family.is_null() {
        let fallback = to_wide("Segoe UI Variable Text");
        GdipCreateFontFamilyFromName(fallback.as_ptr(), null_mut(), &mut family);
    }
    if family.is_null() {
        let fallback2 = to_wide("Segoe UI");
        GdipCreateFontFamilyFromName(fallback2.as_ptr(), null_mut(), &mut family);
    }

    let fonts = CachedFonts {
        family,
        font_title: create_gdip_font(family, 24.0, FontStyleBold),
        font_sub_title: create_gdip_font(family, 21.0, FontStyleBold),
        font_modal_title: create_gdip_font(family, 18.0, FontStyleBold),
        font_bold: create_gdip_font(family, 15.0, FontStyleBold),
        font_desc: create_gdip_font(family, 12.0, FontStyleRegular),
        font_section: create_gdip_font(family, 11.0, FontStyleBold),
        font_tab: create_gdip_font(family, 12.0, FontStyleBold),
        font_btn: create_gdip_font(family, 14.0, FontStyleBold),
    };

    *lock = Some(fonts);
    fonts
}

unsafe fn paint_shadcn_ui(dc: windows_sys::Win32::Graphics::Gdi::HDC, w: i32, h: i32, config: &Config) {
    let mut graphics: *mut GpGraphics = null_mut();
    GdipCreateFromHDC(dc, &mut graphics);
    if graphics.is_null() {
        return;
    }

    GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
    GdipSetTextRenderingHint(graphics, TextRenderingHintClearTypeGridFit);

    // Tô nền Zinc #09090b
    let mut bg_brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(ARGB_BG, &mut bg_brush);
    let mut bg_path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut bg_path);
    GdipAddPathLine(bg_path, 0.0, 0.0, w as f32, 0.0);
    GdipAddPathLine(bg_path, w as f32, 0.0, w as f32, h as f32);
    GdipAddPathLine(bg_path, w as f32, h as f32, 0.0, h as f32);
    GdipClosePathFigure(bg_path);
    GdipFillPath(graphics, bg_brush as *mut GpBrush, bg_path);
    GdipDeletePath(bg_path);
    GdipDeleteBrush(bg_brush as *mut GpBrush);

    let fonts = get_cached_fonts();
    let font_title = fonts.font_title;
    let font_sub_title = fonts.font_sub_title;
    let font_modal_title = fonts.font_modal_title;
    let font_bold = fonts.font_bold;
    let font_desc = fonts.font_desc;
    let font_section = fonts.font_section;
    let font_tab = fonts.font_tab;
    let font_btn = fonts.font_btn;

    let (card_x, card_w, _card_right, right_ctrl, left_text, _) = get_layout_metrics(w);

    let current_page = CURRENT_PAGE.load(Ordering::SeqCst);
    let target_page = TARGET_PAGE.load(Ordering::SeqCst);
    let trans_raw = TRANSITION_PROGRESS.load(Ordering::SeqCst);
    let trans_dir = TRANSITION_DIR.load(Ordering::SeqCst);
    let hover_id = HOVER_ITEM.load(Ordering::SeqCst);

    let progress = trans_raw as f32 / 1000.0;
    let ease = 1.0 - (1.0 - progress).powi(3);
    let slide_distance = (card_w + 48) as f32;

    // Đặt vùng Clip cho nội dung cuộn (0..584), giữ dock đáy cố định hoàn toàn
    GdipSetClipRectI(graphics, 0, 0, w, 584, CombineModeReplace);

    let scroll_y = SCROLL_Y.load(Ordering::SeqCst) as f32;

    if trans_raw >= 1000 {
        render_page_elements(
            graphics,
            current_page,
            0.0,
            scroll_y,
            card_x,
            card_w,
            right_ctrl,
            left_text,
            config,
            hover_id,
            font_title,
            font_sub_title,
            font_bold,
            font_desc,
            font_section,
            font_tab,
            font_btn,
        );
    } else {
        if trans_dir == 1 {
            let offset_curr = -slide_distance * ease;
            let offset_target = slide_distance * (1.0 - ease);

            render_page_elements(
                graphics,
                current_page,
                offset_curr,
                scroll_y,
                card_x,
                card_w,
                right_ctrl,
                left_text,
                config,
                hover_id,
                font_title,
                font_sub_title,
                font_bold,
                font_desc,
                font_section,
                font_tab,
                font_btn,
            );

            render_page_elements(
                graphics,
                target_page,
                offset_target,
                0.0,
                card_x,
                card_w,
                right_ctrl,
                left_text,
                config,
                hover_id,
                font_title,
                font_sub_title,
                font_bold,
                font_desc,
                font_section,
                font_tab,
                font_btn,
            );
        } else {
            let offset_curr = slide_distance * ease;
            let offset_target = -slide_distance * (1.0 - ease);

            render_page_elements(
                graphics,
                current_page,
                offset_curr,
                scroll_y,
                card_x,
                card_w,
                right_ctrl,
                left_text,
                config,
                hover_id,
                font_title,
                font_sub_title,
                font_bold,
                font_desc,
                font_section,
                font_tab,
                font_btn,
            );

            render_page_elements(
                graphics,
                target_page,
                offset_target,
                0.0,
                card_x,
                card_w,
                right_ctrl,
                left_text,
                config,
                hover_id,
                font_title,
                font_sub_title,
                font_bold,
                font_desc,
                font_section,
                font_tab,
                font_btn,
            );
        }
    }

    // Bỏ clip để vẽ Fixed Bottom Dock độc lập
    GdipResetClip(graphics);

    // Fixed Bottom Dock 2 nút Thoát & Đóng (y = 584..h) - Gọn gàng, vừa vặn cân đối
    let dock_y = 584;
    let mut dock_brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(ARGB_BG, &mut dock_brush);
    GdipFillRectangleI(graphics, dock_brush as *mut GpBrush, 0, dock_y, w, h - dock_y);
    GdipDeleteBrush(dock_brush as *mut GpBrush);

    gdiplus_draw_line(graphics, 0, dock_y, w, dock_y, ARGB_DIVIDER, 1.0);

    let btn_w = (card_w - 12) / 2;
    let btn_y = 600;
    let btn_h = 44;

    let exit_bg = if hover_id == 30 { ARGB_DANGER_HOVER } else { ARGB_CARD_BG };
    gdiplus_draw_rounded_card(graphics, card_x, btn_y, btn_w, btn_h, 8, exit_bg, ARGB_DANGER_BORDER, 1.0);
    draw_gdip_text_centered(graphics, font_btn, "Thoát", card_x, btn_y, btn_w, btn_h, ARGB_DANGER_TEXT);

    let btn_close_x = card_x + btn_w + 12;
    let close_bg = if hover_id == 31 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
    gdiplus_draw_rounded_card(graphics, btn_close_x, btn_y, btn_w, btn_h, 8, close_bg, ARGB_WHITE, 1.0);
    draw_gdip_text_centered(graphics, font_btn, "Đóng", btn_close_x, btn_y, btn_w, btn_h, ARGB_TEXT_DARK);

    // ========================================================
    // 🌟 CUSTOM MODAL POPUP (REAL BLUR NỀN, BO GÓC, POP-OUT ANIMATION)
    // ========================================================
    let modal_state = crate::updater::MODAL_STATE.load(Ordering::SeqCst);
    if modal_state > 0 {
        // 1. Commit and delete current GDI+ graphics to flush DC
        GdipDeleteGraphics(graphics);

        // 2. Thực hiện Real Gaussian/Box Blur lên toàn bộ giao diện phía sau
        apply_screen_blur(dc, w, h);

        // 3. Khởi tạo lại GDI+ Graphics trên DC đã làm mờ thật sự
        GdipCreateFromHDC(dc, &mut graphics);
        GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
        GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(graphics, PixelOffsetModeHighQuality);
        GdipSetTextRenderingHint(graphics, TextRenderingHintClearTypeGridFit);

        // 4. Animation Fade-in mượt mà (thuần Alpha, không phóng to thu nhỏ)
        let anim_p = MODAL_ANIM_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
        let ease = 1.0 - (1.0 - anim_p).powi(3);

        // Lớp kính mờ tối (Dark Frosted Glass Tint)
        let overlay_alpha = (0x99 as f32 * ease).round() as u32;
        let overlay_color = (overlay_alpha << 24) | 0x09090b;

        let mut overlay_brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(overlay_color, &mut overlay_brush);
        let mut overlay_path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut overlay_path);
        GdipAddPathLine(overlay_path, 0.0, 0.0, w as f32, 0.0);
        GdipAddPathLine(overlay_path, w as f32, 0.0, w as f32, h as f32);
        GdipAddPathLine(overlay_path, w as f32, h as f32, 0.0, h as f32);
        GdipClosePathFigure(overlay_path);
        GdipFillPath(graphics, overlay_brush as *mut GpBrush, overlay_path);
        GdipDeletePath(overlay_path);
        GdipDeleteBrush(overlay_brush as *mut GpBrush);

        // Helper áp dụng độ mờ Fade cho mọi màu sắc trong Modal
        let fade_color = |c: u32| -> u32 {
            let a = (((c >> 24) & 0xFF) as f32 * ease).round() as u32;
            (a << 24) | (c & 0x00FFFFFF)
        };

        // 5. Card Modal bo góc cố định ở giữa màn hình (Fade-in thanh lịch)
        let modal_w = 400;
        let modal_h = 230;
        let modal_x = (w - modal_w) / 2;
        let modal_y = (h - modal_h) / 2;

        gdiplus_draw_rounded_card(
            graphics,
            modal_x,
            modal_y,
            modal_w,
            modal_h,
            14,
            fade_color(ARGB_MODAL_BG),
            fade_color(ARGB_MODAL_BORDER),
            1.5,
        );

        let modal_btn_y = modal_y + 165;
        let btn_h = 42;

        match modal_state {
            1 => {
                // Đang kiểm tra cập nhật...
                draw_gdip_text_centered(graphics, font_modal_title, "Đang kiểm tra cập nhật...", modal_x, modal_y + 60, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));
                draw_gdip_text_centered(graphics, font_desc, "Đang kết nối máy chủ GitHub, vui lòng chờ.", modal_x, modal_y + 100, modal_w, 24, fade_color(ARGB_TEXT_MUTED));
            }
            2 => {
                // Phát hiện bản mới!
                let tag = crate::updater::LATEST_VERSION_TAG.lock().unwrap().clone();
                draw_gdip_text_centered(graphics, font_modal_title, "Có bản cập nhật mới", modal_x, modal_y + 35, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));

                let desc = format!("Bản {} đã sẵn sàng. Bạn có muốn tải và cài đặt ngay không?", tag);
                draw_gdip_text_multiline(graphics, font_desc, &desc, modal_x + 30, modal_y + 75, modal_w - 60, 60, fade_color(ARGB_TEXT_MUTED));

                // Nút "Để sau" (trái): ID 51
                let btn_w = 166;
                let cancel_x = modal_x + 24;
                let cancel_bg = if hover_id == 51 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
                gdiplus_draw_rounded_card(graphics, cancel_x, modal_btn_y, btn_w, btn_h, 8, fade_color(cancel_bg), fade_color(ARGB_CARD_BORDER), 1.0);
                draw_gdip_text_centered(graphics, font_btn, "Để sau", cancel_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_MUTED));

                // Nút "Cập nhật ngay" (phải): ID 50
                let update_x = modal_x + 210;
                let update_bg = if hover_id == 50 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
                gdiplus_draw_rounded_card(graphics, update_x, modal_btn_y, btn_w, btn_h, 8, fade_color(update_bg), fade_color(ARGB_WHITE), 1.0);
                draw_gdip_text_centered(graphics, font_btn, "Cập nhật ngay", update_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_DARK));
            }
            3 => {
                // Đang tải cập nhật...
                draw_gdip_text_centered(graphics, font_modal_title, "Đang tải bản cập nhật...", modal_x, modal_y + 60, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));
                draw_gdip_text_centered(graphics, font_desc, "HoyuKey sẽ tự động khởi động lại sau khi tải xong.", modal_x, modal_y + 100, modal_w, 24, fade_color(ARGB_TEXT_MUTED));
            }
            4 => {
                // Bản mới nhất!
                draw_gdip_text_centered(graphics, font_modal_title, "Bạn đang ở bản mới nhất", modal_x, modal_y + 40, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));
                let desc = format!("HoyuKey v{} đã là phiên bản mới nhất.", crate::updater::version_display_string());
                draw_gdip_text_centered(graphics, font_desc, &desc, modal_x, modal_y + 85, modal_w, 24, fade_color(ARGB_TEXT_MUTED));

                // Nút "Đã hiểu": ID 50
                let btn_w = 160;
                let ok_btn_x = modal_x + (modal_w - btn_w) / 2;
                let ok_bg = if hover_id == 50 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
                gdiplus_draw_rounded_card(graphics, ok_btn_x, modal_btn_y, btn_w, btn_h, 8, fade_color(ok_bg), fade_color(ARGB_WHITE), 1.0);
                draw_gdip_text_centered(graphics, font_btn, "Đã hiểu", ok_btn_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_DARK));
            }
            5 => {
                // Lỗi kết nối - Dùng màu chữ ARGB_TEXT_PRIMARY đồng nhất, sang trọng, không dùng màu đỏ
                draw_gdip_text_centered(graphics, font_modal_title, "Không kiểm tra được cập nhật", modal_x, modal_y + 40, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));
                draw_gdip_text_centered(graphics, font_desc, "Vui lòng kiểm tra lại kết nối mạng Internet.", modal_x, modal_y + 85, modal_w, 24, fade_color(ARGB_TEXT_MUTED));

                let btn_w = 160;
                let ok_btn_x = modal_x + (modal_w - btn_w) / 2;
                let ok_bg = if hover_id == 50 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
                gdiplus_draw_rounded_card(graphics, ok_btn_x, modal_btn_y, btn_w, btn_h, 8, fade_color(ok_bg), fade_color(ARGB_WHITE), 1.0);
                draw_gdip_text_centered(graphics, font_btn, "Đã hiểu", ok_btn_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_DARK));
            }
            6 => {
                // Crash Log Popup (Chế độ nerd)
                draw_gdip_text_centered(graphics, font_modal_title, "HoyuKey vừa gặp sự cố", modal_x, modal_y + 24, modal_w, 32, fade_color(ARGB_TEXT_PRIMARY));
                let log = CRASH_LOG_TEXT.lock().unwrap().clone();
                let preview: String = log.lines().take(4).collect::<Vec<_>>().join("\n");
                draw_gdip_text_multiline(graphics, font_desc, &preview, modal_x + 24, modal_y + 64, modal_w - 48, 88, fade_color(ARGB_TEXT_MUTED));

                let btn_w = 166;
                let close_x = modal_x + 24;
                let close_bg = if hover_id == 51 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
                gdiplus_draw_rounded_card(graphics, close_x, modal_btn_y, btn_w, btn_h, 8, fade_color(close_bg), fade_color(ARGB_CARD_BORDER), 1.0);
                draw_gdip_text_centered(graphics, font_btn, "Đóng", close_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_MUTED));

                let copy_x = modal_x + 210;
                let copy_bg = if hover_id == 50 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
                let copy_label = if CRASH_COPIED.load(Ordering::SeqCst) { "Đã copy" } else { "Copy log" };
                gdiplus_draw_rounded_card(graphics, copy_x, modal_btn_y, btn_w, btn_h, 8, fade_color(copy_bg), fade_color(ARGB_WHITE), 1.0);
                draw_gdip_text_centered(graphics, font_btn, copy_label, copy_x, modal_btn_y, btn_w, btn_h, fade_color(ARGB_TEXT_DARK));
            }
            _ => {}
        }
    }

    GdipDeleteGraphics(graphics);
}

unsafe fn render_page_elements(
    graphics: *mut GpGraphics,
    page: u8,
    offset_x: f32,
    scroll_y: f32,
    base_card_x: i32,
    card_w: i32,
    base_right_ctrl: i32,
    base_left_text: i32,
    config: &Config,
    hover_id: i32,
    font_title: *mut GpFont,
    font_sub_title: *mut GpFont,
    font_bold: *mut GpFont,
    font_desc: *mut GpFont,
    font_section: *mut GpFont,
    font_tab: *mut GpFont,
    font_btn: *mut GpFont,
) {
    let card_x = (base_card_x as f32 + offset_x).round() as i32;
    let right_ctrl = (base_right_ctrl as f32 + offset_x).round() as i32;
    let left_text = (base_left_text as f32 + offset_x).round() as i32;
    let sy = scroll_y.round() as i32;

    if page == 0 {
        // ========================================================
        // 🏠 TRANG CHỦ (HOME DASHBOARD) - CÓ THỂ CUỘN CHUỘT MƯỢT MÀ
        // ========================================================

        // 1. Header tinh gọn: "Xin chào, [username]!"
        let username = get_current_username();
        let greeting = format!("Xin chào, {}!", username);
        draw_gdip_text(graphics, font_title, &greeting, card_x, 20 - sy, ARGB_TEXT_PRIMARY, false);

        // 2. Thanh Search (y = 62..102, h = 40)
        let is_search_focused = SEARCH_FOCUSED.load(Ordering::SeqCst);
        let search_query = {
            let q = SEARCH_QUERY.lock().unwrap();
            q.clone()
        };
        let has_query = !search_query.is_empty();
        let is_selected_all = SEARCH_SELECTED_ALL.load(Ordering::SeqCst);

        let search_y = 62 - sy;
        let search_h = 40;
        let search_bg = if is_search_focused { 0xFF242428 } else { 0xFF1C1C1F };
        let search_border = if is_search_focused { ARGB_WHITE } else { ARGB_CARD_BORDER };

        gdiplus_draw_rounded_card(graphics, card_x, search_y, card_w, search_h, 8, search_bg, search_border, 1.0);

        // Vector Search Icon
        let search_icon_color = if is_search_focused { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED };
        draw_vector_search_icon(graphics, card_x + 20, search_y + 20, search_icon_color);

        // Text input area
        let text_input_x = card_x + 38;
        let max_input_w = (card_w - 70) as f32;

        if !has_query {
            // Draw placeholder vertically centered in search_y..search_y+40
            let wide = to_wide("Tìm kiếm cài đặt, tính năng...");
            let rect = RectF {
                X: text_input_x as f32,
                Y: search_y as f32,
                Width: max_input_w,
                Height: search_h as f32,
            };
            let mut format: *mut GpStringFormat = null_mut();
            GdipCreateStringFormat(0x00001000, 0, &mut format);
            GdipSetStringFormatLineAlign(format, StringAlignmentCenter);

            let mut brush: *mut GpSolidFill = null_mut();
            GdipCreateSolidFill(ARGB_TEXT_MUTED, &mut brush);
            GdipDrawString(graphics, wide.as_ptr(), wide.len() as i32 - 1, font_desc, &rect, format, brush as *mut GpBrush);
            GdipDeleteBrush(brush as *mut GpBrush);
            GdipDeleteStringFormat(format);

            // Blinking caret at beginning if focused
            if is_search_focused {
                let is_caret_visible = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() / 530) % 2 == 0;
                if is_caret_visible {
                    gdiplus_draw_line(graphics, text_input_x, search_y + 11, text_input_x, search_y + 29, ARGB_WHITE, 1.5);
                }
            }
        } else {
            let text_w = measure_gdip_text_width(graphics, font_bold, &search_query);

            if is_selected_all {
                // Draw selection highlight rectangle
                let sel_x = text_input_x - 2;
                let sel_y = search_y + 9;
                let sel_w = (text_w + 4.0).ceil() as i32;
                let sel_h = 22;
                gdiplus_draw_rounded_card(graphics, sel_x, sel_y, sel_w, sel_h, 3, 0xFF264F78, 0, 0.0);
            }

            // Draw query text vertically centered
            let wide = to_wide(&search_query);
            let rect = RectF {
                X: text_input_x as f32,
                Y: search_y as f32,
                Width: max_input_w,
                Height: search_h as f32,
            };
            let mut format: *mut GpStringFormat = null_mut();
            GdipCreateStringFormat(0x00001000, 0, &mut format);
            GdipSetStringFormatLineAlign(format, StringAlignmentCenter);

            let mut brush: *mut GpSolidFill = null_mut();
            GdipCreateSolidFill(ARGB_TEXT_PRIMARY, &mut brush);
            GdipDrawString(graphics, wide.as_ptr(), wide.len() as i32 - 1, font_bold, &rect, format, brush as *mut GpBrush);
            GdipDeleteBrush(brush as *mut GpBrush);
            GdipDeleteStringFormat(format);

            // Blinking caret at end of text if focused and not selected all
            if is_search_focused && !is_selected_all {
                let is_caret_visible = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() / 530) % 2 == 0;
                if is_caret_visible {
                    let caret_x = (text_input_x as f32 + text_w).round() as i32;
                    gdiplus_draw_line(graphics, caret_x, search_y + 11, caret_x, search_y + 29, ARGB_WHITE, 1.5);
                }
            }

            // Nút Clear "✕"
            let clear_btn_x = card_x + card_w - 22;
            let clear_color = if hover_id == 101 { ARGB_WHITE } else { ARGB_TEXT_MUTED };
            draw_vector_close_icon(graphics, clear_btn_x, search_y + 20, clear_color);
        }

        if !has_query {
            let search_anim_p = SEARCH_ANIM_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            let search_ease = 1.0 - (1.0 - search_anim_p).powi(3);
            let home_anim_y = ((1.0 - search_ease) * 10.0).round() as i32;

            // 3. Card Trạng thái hệ thống (y = 114..182, cao 68px)
            let mode_p = MODE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            let mode_ease = 1.0 - (1.0 - mode_p).powi(3);

            let status_y = 114 - sy + home_anim_y;
            let status_bg = if hover_id == 10 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
            gdiplus_draw_rounded_card(graphics, card_x, status_y, card_w, 68, 10, status_bg, ARGB_CARD_BORDER, 1.0);

            // Icon E và V ở vị trí bên trái
            let icon_x = left_text;
            let icon_y = status_y + 16;
            let icon_size = 36;

            gdiplus_draw_image_alpha(graphics, icon_x, icon_y, icon_size, icon_size, E_BGRA_32, 32, 32, 1.0 - mode_ease);
            gdiplus_draw_image_alpha(graphics, icon_x, icon_y, icon_size, icon_size, V_BGRA_32, 32, 32, mode_ease);

            // Tiêu đề & mô tả trạng thái
            let text_x = icon_x + icon_size + 14;
            let status_str = if mode_ease >= 0.5 {
                "Tiếng Việt đang bật"
            } else {
                "Tiếng Việt đang tắt"
            };
            draw_gdip_text(graphics, font_bold, status_str, text_x, status_y + 13, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Bấm để đổi hoặc dùng phím tắt", text_x, status_y + 37, ARGB_TEXT_MUTED, false);

            // Pill tóm tắt Kiểu gõ · Bảng mã ở góc phải card trạng thái
            let method_str = match config.input_method {
                InputMethod::Telex => "Telex",
                InputMethod::Vni => "VNI",
            };
            let charset_str = match config.charset {
                Charset::Unicode => "Unicode",
                Charset::Tcvn3 => "TCVN3",
                Charset::VniWindows => "VNI",
            };
            let badge_text = format!("{} · {}", method_str, charset_str);
            let badge_w = (measure_gdip_text_width(graphics, font_section, &badge_text).ceil() as i32 + 18).max(86);
            let badge_h = 26;
            let badge_x = right_ctrl - badge_w;
            let badge_y = status_y + (68 - badge_h) / 2;
            gdiplus_draw_rounded_card(graphics, badge_x, badge_y, badge_w, badge_h, 13, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text_centered(graphics, font_section, &badge_text, badge_x, badge_y, badge_w, badge_h, ARGB_TEXT_MUTED);

            // 4. Nhóm TIỆN ÍCH (2 cột nằm ngang: Gõ tắt | Chuyển mã)
            draw_gdip_text(graphics, font_section, "TIỆN ÍCH", card_x + 4, 196 - sy + home_anim_y, ARGB_STATUS_MUTED, false);

            let tile_y = 218 - sy + home_anim_y;
            let tile_h = 62;
            let half_w = (card_w - 10) / 2;
            let right_tile_x = card_x + half_w + 10;

            // Ô trái: Gõ tắt
            let macro_bg = if hover_id == 16 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
            gdiplus_draw_rounded_card(graphics, card_x, tile_y, half_w, tile_h, 10, macro_bg, ARGB_CARD_BORDER, 1.0);
            gdiplus_draw_rounded_card(graphics, card_x + 14, tile_y + 11, 40, 40, 20, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
            draw_vector_book_icon(graphics, card_x + 34, tile_y + 31, ARGB_TEXT_PRIMARY);
            draw_gdip_text(graphics, font_bold, "Gõ tắt", card_x + 64, tile_y + 11, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Từ viết tắt", card_x + 64, tile_y + 35, ARGB_TEXT_MUTED, false);
            draw_vector_chevron_right(
                graphics,
                card_x + half_w - 18,
                tile_y + 31,
                if hover_id == 16 { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED },
            );

            // Ô phải: Chuyển mã
            let tk_bg = if hover_id == 17 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
            gdiplus_draw_rounded_card(graphics, right_tile_x, tile_y, card_w - half_w - 10, tile_h, 10, tk_bg, ARGB_CARD_BORDER, 1.0);
            gdiplus_draw_rounded_card(graphics, right_tile_x + 14, tile_y + 11, 40, 40, 20, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
            draw_vector_swap_icon(graphics, right_tile_x + 34, tile_y + 31, ARGB_TEXT_PRIMARY);
            draw_gdip_text(graphics, font_bold, "Chuyển mã", right_tile_x + 64, tile_y + 11, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Ctrl+Shift+F6", right_tile_x + 64, tile_y + 35, ARGB_TEXT_MUTED, false);
            draw_vector_chevron_right(
                graphics,
                card_x + card_w - 18,
                tile_y + 31,
                if hover_id == 17 { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED },
            );

            // 5. Nhóm CÀI ĐẶT (1 card liền 4 hàng gọn gàng, không cần cuộn)
            draw_gdip_text(graphics, font_section, "CÀI ĐẶT", card_x + 4, 294 - sy + home_anim_y, ARGB_STATUS_MUTED, false);

            let group_y = 316 - sy + home_anim_y;
            let row_h = 62;
            gdiplus_draw_rounded_card(graphics, card_x, group_y, card_w, row_h * 4, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            let rows: [(i32, &str, &str, u8); 4] = [
                (11, "Gõ tiếng Việt", "Kiểu gõ, bỏ dấu, hỗ trợ viết", 0),
                (12, "Hệ thống & Phím tắt", "Khởi động, phím tắt, âm báo, RAM", 1),
                (15, "Nâng cao", "Trình duyệt, theo ứng dụng, chế độ nerd", 2),
                (13, "Giới thiệu & Cập nhật", "Phiên bản, kiểm tra cập nhật, nhật ký", 3),
            ];

            for (idx, &(hid, title, desc, icon_kind)) in rows.iter().enumerate() {
                let ry = group_y + idx as i32 * row_h;
                let is_hov = hover_id == hid;
                if is_hov {
                    gdiplus_draw_rounded_card(graphics, card_x + 4, ry + 4, card_w - 8, row_h - 8, 8, ARGB_CARD_HOVER, 0, 0.0);
                }
                if idx > 0 {
                    gdiplus_draw_line(graphics, left_text, ry, right_ctrl, ry, ARGB_DIVIDER, 1.0);
                }

                gdiplus_draw_rounded_card(graphics, left_text, ry + 11, 40, 40, 20, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
                match icon_kind {
                    0 => draw_vector_keyboard_icon(graphics, left_text + 20, ry + 31, ARGB_TEXT_PRIMARY),
                    1 => draw_vector_sliders_icon(graphics, left_text + 20, ry + 31, ARGB_TEXT_PRIMARY),
                    2 => draw_vector_gear_icon(graphics, left_text + 20, ry + 31, ARGB_TEXT_PRIMARY),
                    _ => draw_vector_info_icon(graphics, left_text + 20, ry + 31, ARGB_TEXT_PRIMARY),
                }

                draw_gdip_text(graphics, font_bold, title, left_text + 52, ry + 10, ARGB_TEXT_PRIMARY, false);
                draw_gdip_text(graphics, font_desc, desc, left_text + 52, ry + 34, ARGB_TEXT_MUTED, false);
                draw_vector_chevron_right(
                    graphics,
                    right_ctrl - 12,
                    ry + 31,
                    if is_hov { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED },
                );
            }
        } else {
            // Render Search Results with slide-in animation:
            let search_anim_p = SEARCH_ANIM_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            let search_ease = 1.0 - (1.0 - search_anim_p).powi(3);
            let anim_offset_y = ((1.0 - search_ease) * 10.0).round() as i32;

            let results = get_filtered_search_items(&search_query);
            let result_title = format!("KẾT QUẢ TÌM KIẾM ({})", results.len());
            draw_gdip_text(graphics, font_section, &result_title, card_x + 4, 114 - sy + anim_offset_y, ARGB_STATUS_MUTED, false);

            if results.is_empty() {
                let no_res_text = format!("Không tìm thấy cài đặt phù hợp với \"{}\"", search_query);
                draw_gdip_text(graphics, font_bold, &no_res_text, card_x + 4, 148 - sy + anim_offset_y, ARGB_TEXT_PRIMARY, false);
                draw_gdip_text(graphics, font_desc, "Gợi ý: telex, vni, dấu, hoa, ram, trình duyệt, khởi động...", card_x + 4, 176 - sy + anim_offset_y, ARGB_TEXT_MUTED, false);
            } else {
                let max_text_w = ((right_ctrl - 64) - (left_text + 52)).max(100) as f32;

                for (idx, item) in results.iter().enumerate() {
                    let item_y = 140 + (idx as i32) * 74 - sy + anim_offset_y;
                    let is_item_hovered = hover_id == 1000 + idx as i32;
                    let item_bg = if is_item_hovered { ARGB_CARD_HOVER } else { ARGB_CARD_BG };

                    gdiplus_draw_rounded_card(graphics, card_x, item_y, card_w, 62, 10, item_bg, ARGB_CARD_BORDER, 1.0);

                    // Category icon
                    gdiplus_draw_rounded_card(graphics, left_text, item_y + 11, 40, 40, 20, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
                    if item.id == 25 {
                        draw_vector_swap_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY);
                    } else {
                        match item.category {
                            "Cài đặt đánh máy" | "Gõ tiếng Việt" => draw_vector_keyboard_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                            "Hỗ trợ viết" => draw_vector_pen_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                            "Nâng cao" => draw_vector_gear_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                            "Cài đặt HoyuKey" | "Hệ thống & Phím tắt" => draw_vector_sliders_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                            "Công cụ" => draw_vector_swap_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                            _ => draw_vector_info_icon(graphics, left_text + 20, item_y + 31, ARGB_TEXT_PRIMARY),
                        }
                    }

                    let is_disabled_item = item.id == 24 && !{
                        let state = GLOBAL_STATE.lock().unwrap();
                        state.config.switch_key_enabled
                    };

                    let title_color = if is_disabled_item { ARGB_STATUS_MUTED } else { ARGB_TEXT_PRIMARY };
                    let desc_color = if is_disabled_item { 0xFF454550 } else { ARGB_TEXT_MUTED };

                    // Title & Description (truncated to prevent bleeding behind switches/arrows)
                    let title_display = truncate_text_to_width(graphics, font_bold, item.title, max_text_w);
                    draw_gdip_text(graphics, font_bold, &title_display, left_text + 52, item_y + 10, title_color, false);

                    let desc_display = truncate_text_to_width(graphics, font_desc, item.desc, max_text_w);
                    draw_gdip_text(graphics, font_desc, &desc_display, left_text + 52, item_y + 34, desc_color, false);

                    // Right control: Toggle or Action Chevron
                    match item.kind {
                        SearchItemKind::Toggle => {
                            let p = if is_disabled_item { 0.0 } else { get_item_toggle_progress(item.id) };
                            draw_animated_switch(graphics, right_ctrl - 50, item_y + 18, p);
                        }
                        SearchItemKind::Action(_) => {
                            let arrow_color = if is_item_hovered { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED };
                            draw_vector_chevron_right(graphics, right_ctrl - 12, item_y + 31, arrow_color);
                        }
                    }
                }
            }
        }
    } else {
        // ========================================================
        // 📱 CÁC TRANG CON (SUBPAGES) - CÁC THÀNH PHẦN CUỘN NẰM PHÍA SAU
        // ========================================================
        if page == 1 {
            // Card 1: Kiểu gõ chính (y = 86..162, cao 76px)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, 76, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Kiểu gõ chính", left_text, 99 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Telex hoặc VNI", left_text, 125 - sy, ARGB_TEXT_MUTED, false);

            let method_progress = INPUT_METHOD_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_tabs(
                graphics,
                right_ctrl - 200,
                102 - sy,
                &["Telex", "VNI"],
                96,
                36,
                method_progress,
                font_tab,
                true,
                255,
            );

            // Card 2: 6 Tùy chọn đánh máy thông minh (y = 174..602, cao 428px)
            gdiplus_draw_rounded_card(graphics, card_x, 174 - sy, card_w, 428, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Bỏ dấu kiểu mới
            draw_gdip_text(graphics, font_bold, "Bỏ dấu kiểu mới", left_text, 188 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Đặt dấu ở âm thứ hai (hòa, thúy thay vì hoà, thuý)", left_text, 212 - sy, ARGB_TEXT_MUTED, false);
            let tone_progress = MODERN_TONE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 194 - sy, tone_progress);

            gdiplus_draw_line(graphics, left_text, 246 - sy, right_ctrl, 246 - sy, ARGB_DIVIDER, 1.0);

            // 2. Bỏ dấu tự do
            draw_gdip_text(graphics, font_bold, "Bỏ dấu tự do", left_text, 260 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Gõ dấu hoặc thêm mũ ở bất kỳ vị trí nào trong từ", left_text, 284 - sy, ARGB_TEXT_MUTED, false);
            let free_marking_progress = FREE_MARKING_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 266 - sy, free_marking_progress);

            gdiplus_draw_line(graphics, left_text, 318 - sy, right_ctrl, 318 - sy, ARGB_DIVIDER, 1.0);

            // 3. Tự chỉnh dấu khi sửa từ
            draw_gdip_text(graphics, font_bold, "Tự chỉnh dấu khi sửa từ", left_text, 332 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Tự động đổi vị trí dấu khi chèn ký tự vào giữa từ", left_text, 356 - sy, ARGB_TEXT_MUTED, false);
            let modify_progress = MODIFY_TONE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 338 - sy, modify_progress);

            gdiplus_draw_line(graphics, left_text, 390 - sy, right_ctrl, 390 - sy, ARGB_DIVIDER, 1.0);

            // 4. Nhận diện tiếng Anh
            draw_gdip_text(graphics, font_bold, "Nhận diện tiếng Anh", left_text, 404 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Giữ nguyên từ tiếng Anh thông dụng (file, fix, link, game)", left_text, 428 - sy, ARGB_TEXT_MUTED, false);
            let smart_english_progress = SMART_ENGLISH_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 410 - sy, smart_english_progress);

            gdiplus_draw_line(graphics, left_text, 462 - sy, right_ctrl, 462 - sy, ARGB_DIVIDER, 1.0);

            // 5. Khôi phục phím khi gõ sai
            draw_gdip_text(graphics, font_bold, "Khôi phục phím khi gõ sai", left_text, 476 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Hoàn lại ký tự ban đầu khi nhập từ không hợp lệ", left_text, 500 - sy, ARGB_TEXT_MUTED, false);
            let restore_progress = AUTO_RESTORE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 482 - sy, restore_progress);

            gdiplus_draw_line(graphics, left_text, 534 - sy, right_ctrl, 534 - sy, ARGB_DIVIDER, 1.0);

            // 6. Telex giản lược (mặc định tắt, tự động disable khi chọn VNI)
            let is_vni = config.input_method == InputMethod::Vni;
            let telex_title_color = if is_vni { ARGB_STATUS_MUTED } else { ARGB_TEXT_PRIMARY };
            let telex_desc_color = if is_vni { 0x50808080 } else { ARGB_TEXT_MUTED };
            draw_gdip_text(graphics, font_bold, "Telex giản lược", left_text, 548 - sy, telex_title_color, false);
            draw_gdip_text(graphics, font_desc, "Không hoàn tác dấu, phím w đứng riêng ra chữ w", left_text, 572 - sy, telex_desc_color, false);
            let simple_progress = if is_vni { 0.0 } else { SIMPLE_TELEX_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0 };
            draw_animated_switch(graphics, right_ctrl - 50, 554 - sy, simple_progress);

            // Card 3: Bảng mã (y = 614..736, cao 122px - đặt 3 tab xuống dòng riêng cho thoáng)
            gdiplus_draw_rounded_card(graphics, card_x, 614 - sy, card_w, 122, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Bảng mã", left_text, 626 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Chọn bảng mã xuất ký tự", left_text, 650 - sy, ARGB_TEXT_MUTED, false);

            let charset_progress = CHARSET_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            let cs_total_w = card_w - 40;
            let cs_tab_w = (cs_total_w - 8) / 3;
            draw_animated_tabs(
                graphics,
                left_text,
                680 - sy,
                &["Unicode", "TCVN3", "VNI-Windows"],
                cs_tab_w,
                34,
                charset_progress,
                font_tab,
                true,
                255,
            );

            // Mục nhỏ "HỖ TRỢ VIẾT" (gộp vào Gõ tiếng Việt)
            draw_gdip_text(graphics, font_section, "HỖ TRỢ VIẾT", card_x + 4, 752 - sy, ARGB_STATUS_MUTED, false);

            // Card 4: 3 tùy chọn hỗ trợ viết (y = 774..988, cao 214px)
            gdiplus_draw_rounded_card(graphics, card_x, 774 - sy, card_w, 214, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Tự động viết hoa đầu dòng
            draw_gdip_text(graphics, font_bold, "Tự động viết hoa đầu dòng", left_text, 788 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Viết hoa chữ cái đầu tiên khi mở đầu dòng mới", left_text, 812 - sy, ARGB_TEXT_MUTED, false);
            let caps_line_p = AUTO_CAPS_LINE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 794 - sy, caps_line_p);

            gdiplus_draw_line(graphics, left_text, 846 - sy, right_ctrl, 846 - sy, ARGB_DIVIDER, 1.0);

            // 2. Tự động viết hoa sau dấu chấm
            draw_gdip_text(graphics, font_bold, "Tự động viết hoa sau dấu chấm", left_text, 860 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Viết hoa chữ cái đầu tiên sau các dấu ngắt câu (. ? !)", left_text, 884 - sy, ARGB_TEXT_MUTED, false);
            let caps_sent_p = AUTO_CAPS_SENTENCE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 866 - sy, caps_sent_p);

            gdiplus_draw_line(graphics, left_text, 918 - sy, right_ctrl, 918 - sy, ARGB_DIVIDER, 1.0);

            // 3. Tự động chấm câu khi xuống dòng
            draw_gdip_text(graphics, font_bold, "Tự động chấm câu khi xuống dòng", left_text, 932 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Thêm dấu chấm nếu chưa có khi nhấn Enter hoặc gửi", left_text, 956 - sy, ARGB_TEXT_MUTED, false);
            let period_enter_p = AUTO_PERIOD_ENTER_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 938 - sy, period_enter_p);
        } else if page == 2 {
            let anim_sw = SWITCH_KEY_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let ease_sw = 1.0 - (1.0 - anim_sw).powi(3);
            let card1_h = (68.0 + 54.0 * ease_sw).round() as i32;

            // Card 1: Phím tắt chuyển đổi chế độ (cao động card1_h, y = 86.. 86+card1_h)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, card1_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Phím tắt chuyển đổi", left_text, 102 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Chuyển nhanh giữa Tiếng Việt và Tiếng Anh", left_text, 126 - sy, ARGB_TEXT_MUTED, false);

            let sw_enabled_progress = SWITCH_KEY_ENABLED_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 104 - sy, sw_enabled_progress);

            if ease_sw > 0.02 {
                let switch_progress = SWITCH_KEY_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
                let sw_total_w = card_w - 40;
                let sw_tab_w = (sw_total_w - 8) / 2;
                let alpha_u8 = (255.0 * ease_sw).clamp(0.0, 255.0) as u8;
                draw_animated_tabs(
                    graphics,
                    left_text,
                    152 - sy,
                    &["Ctrl + Shift", "Alt + Z"],
                    sw_tab_w,
                    36,
                    switch_progress,
                    font_tab,
                    true,
                    alpha_u8,
                );
            }

            // Card 2: Khởi động cùng Windows (cao 76px)
            let card2_y = 86 + card1_h + 12 - sy;
            gdiplus_draw_rounded_card(graphics, card_x, card2_y, card_w, 76, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Khởi động cùng Windows", left_text, card2_y + 14, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Tự động chạy HoyuKey khi đăng nhập máy tính", left_text, card2_y + 38, ARGB_TEXT_MUTED, false);
            let autostart_progress = START_WITH_WINDOWS_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, card2_y + 21, autostart_progress);

            // Mục nhỏ "THÔNG BÁO & ÂM THANH"
            let notif_header_y = card2_y + 76 + 14;
            draw_gdip_text(graphics, font_section, "THÔNG BÁO & ÂM THANH", card_x + 4, notif_header_y, ARGB_STATUS_MUTED, false);

            // Card Thông báo & Âm thanh: 3 tùy chọn (cao 216px)
            let notif_card_y = notif_header_y + 22;
            gdiplus_draw_rounded_card(graphics, card_x, notif_card_y, card_w, 216, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Thông báo khởi động
            draw_gdip_text(graphics, font_bold, "Thông báo khi khởi động", left_text, notif_card_y + 14, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "HoyuKey đã kích hoạt và sẵn sàng!", left_text, notif_card_y + 38, ARGB_TEXT_MUTED, false);
            let notify_startup_p = NOTIFY_STARTUP_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, notif_card_y + 21, notify_startup_p);

            gdiplus_draw_line(graphics, left_text, notif_card_y + 72, right_ctrl, notif_card_y + 72, ARGB_DIVIDER, 1.0);

            // 2. Thông báo chuyển ngôn ngữ
            draw_gdip_text(graphics, font_bold, "Thông báo chuyển ngôn ngữ", left_text, notif_card_y + 86, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Hiện thông báo mỗi khi bật hoặc tắt Tiếng Việt", left_text, notif_card_y + 110, ARGB_TEXT_MUTED, false);
            let notify_toggle_p = NOTIFY_TOGGLE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, notif_card_y + 93, notify_toggle_p);

            gdiplus_draw_line(graphics, left_text, notif_card_y + 144, right_ctrl, notif_card_y + 144, ARGB_DIVIDER, 1.0);

            // 3. Âm thanh khi chuyển ngôn ngữ (kiểu UniKey)
            draw_gdip_text(graphics, font_bold, "Âm thanh khi chuyển ngôn ngữ", left_text, notif_card_y + 158, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Phát tiếng bíp ngắn khi đổi chế độ bằng phím tắt", left_text, notif_card_y + 182, ARGB_TEXT_MUTED, false);
            let beep_toggle_p = BEEP_ON_TOGGLE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, notif_card_y + 165, beep_toggle_p);

            // Card 3: Điều chỉnh RAM chạy nền (Memory Limiter)
            let anim_p = RAM_LIMIT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim_ease = 1.0 - (1.0 - anim_p).powi(3);
            let card3_h = (70.0 + 82.0 * anim_ease).round() as i32;
            let card3_y = notif_card_y + 216 + 12;
            gdiplus_draw_rounded_card(graphics, card_x, card3_y, card_w, card3_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            draw_gdip_text(graphics, font_bold, "Điều chỉnh RAM chạy nền", left_text, card3_y + 14, ARGB_TEXT_PRIMARY, false);
            draw_vector_warning_icon(graphics, left_text + 195, card3_y + 24, ARGB_ALERT_TEXT);
            draw_gdip_text(graphics, font_desc, "Em <3 RAM hãy cho em RAM~", left_text, card3_y + 38, ARGB_TEXT_MUTED, false);
            let ram_limit_p = RAM_LIMIT_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, card3_y + 20, ram_limit_p);

            if anim_ease > 0.02 {
                let alpha_u8 = (255.0 * anim_ease).clamp(0.0, 255.0) as u32;
                let divider_color = (alpha_u8 << 24) | (ARGB_DIVIDER & 0x00FFFFFF);
                gdiplus_draw_line(graphics, left_text, card3_y + 64, right_ctrl, card3_y + 64, divider_color, 1.0);

                // 1. Inline Alert Cảnh báo
                let alert_y = card3_y + 72;
                let alert_h = 30;
                let alert_w = card_w - 40;
                let alert_bg = (alpha_u8.min(34) << 24) | (ARGB_ALERT_BG & 0x00FFFFFF);
                let alert_border = (alpha_u8.min(90) << 24) | (ARGB_ALERT_BORDER & 0x00FFFFFF);
                gdiplus_draw_rounded_card(graphics, left_text, alert_y, alert_w, alert_h, 6, alert_bg, alert_border, 1.0);

                let alert_text_color = (alpha_u8 << 24) | (ARGB_ALERT_TEXT & 0x00FFFFFF);
                draw_gdip_text_centered(graphics, font_desc, "⚠ Chỉ sử dụng nếu bạn biết bạn đang làm gì!", left_text, alert_y, alert_w, alert_h, alert_text_color);

                // 2. Các mốc cấu hình (Segmented presets: 512 KB, 1 MB, 2 MB, ĐÙ)
                let pill_y = alert_y + alert_h + 8;
                let pill_h = 32;
                let presets: [(u32, &str); 4] = [(0, "512 KB"), (1, "1 MB"), (2, "2 MB"), (4, "ĐÙ")];
                let current_limit = {
                    let state = GLOBAL_STATE.lock().unwrap();
                    state.config.max_ram_mb
                };
                let btn_w = (alert_w - 18) / 4;

                for (idx, &(mb, label)) in presets.iter().enumerate() {
                    let bx = left_text + idx as i32 * (btn_w + 6);
                    let is_active = current_limit == mb;
                    let (bg, border, text_color) = if is_active {
                        (
                            (alpha_u8 << 24) | (ARGB_WHITE & 0x00FFFFFF),
                            (alpha_u8 << 24) | (ARGB_WHITE & 0x00FFFFFF),
                            (alpha_u8 << 24) | (ARGB_TEXT_DARK & 0x00FFFFFF),
                        )
                    } else {
                        let is_hover = hover_id == (481 + idx as i32);
                        let bg_color = if is_hover { ARGB_CARD_HOVER } else { ARGB_PILL_TRACK };
                        (
                            (alpha_u8 << 24) | (bg_color & 0x00FFFFFF),
                            (alpha_u8 << 24) | (ARGB_CARD_BORDER & 0x00FFFFFF),
                            (alpha_u8 << 24) | (ARGB_TEXT_MUTED & 0x00FFFFFF),
                        )
                    };
                    gdiplus_draw_rounded_card(graphics, bx, pill_y, btn_w, pill_h, 6, bg, border, 1.0);
                    draw_gdip_text_centered(graphics, font_btn, label, bx, pill_y, btn_w, pill_h, text_color);
                }
            }

        } else if page == 3 {
            // Card 1: Logo, Tên & Nút Kiểm tra Cập nhật (y = 86..304, cao 218px)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, 218, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            let center_x = card_x + card_w / 2;
            gdiplus_draw_image(graphics, center_x - 30, 104 - sy, 60, 60, LOGO_BGRA_128, 128, 128);

            draw_gdip_text_centered(graphics, font_title, "HoyuKey", card_x, 172 - sy, card_w, 30, ARGB_TEXT_PRIMARY);

            let ver_text = format!("Phiên bản: v{}", crate::updater::version_display_string());
            draw_gdip_text_centered(graphics, font_desc, &ver_text, card_x, 206 - sy, card_w, 22, ARGB_TEXT_MUTED);

            // Hàng 2 nút: "Kiểm tra cập nhật" (chính) + "Website chính thức" (xám)
            let (btn_update_x, btn_web_x, btn_y_base, btn_w, btn_h) = about_action_buttons_rect(card_x, card_w);
            let btn_y = btn_y_base - sy;

            let update_btn_bg = if hover_id == 25 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
            gdiplus_draw_rounded_card(graphics, btn_update_x, btn_y, btn_w, btn_h, 8, update_btn_bg, ARGB_WHITE, 1.0);
            draw_gdip_text_centered(graphics, font_btn, "Kiểm tra cập nhật", btn_update_x, btn_y, btn_w, btn_h, ARGB_TEXT_DARK);

            let web_btn_bg = if hover_id == 28 { ARGB_CARD_BORDER } else { ARGB_PILL_TRACK };
            let web_btn_text = if hover_id == 28 { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED };
            gdiplus_draw_rounded_card(graphics, btn_web_x, btn_y, btn_w, btn_h, 8, web_btn_bg, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text_centered(graphics, font_btn, "Website chính thức", btn_web_x, btn_y, btn_w, btn_h, web_btn_text);

            // Card 2: Cài đặt cập nhật (2 công tắc)
            let opt_y = 316 - sy;
            gdiplus_draw_rounded_card(graphics, card_x, opt_y, card_w, 144, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Cập nhật cả bản thử nghiệm
            draw_gdip_text(graphics, font_bold, "Cập nhật cả bản thử nghiệm", left_text, opt_y + 14, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Bao gồm cả các bản thử nghiệm (pre-release) sớm nhất", left_text, opt_y + 38, ARGB_TEXT_MUTED, false);
            let prerelease_p = UPDATE_PRERELEASE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, opt_y + 20, prerelease_p);

            gdiplus_draw_line(graphics, left_text, opt_y + 72, right_ctrl, opt_y + 72, ARGB_DIVIDER, 1.0);

            // 2. Tự động kiểm tra cập nhật
            draw_gdip_text(graphics, font_bold, "Tự động kiểm tra cập nhật", left_text, opt_y + 86, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Kiểm tra và thông báo phiên bản mới khi khởi động app", left_text, opt_y + 110, ARGB_TEXT_MUTED, false);
            let auto_check_p = AUTO_CHECK_UPDATES_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, opt_y + 92, auto_check_p);

            // Card 3: Changelog Nhật ký thay đổi (Chỉ hiển thị phần "Có gì mới?" đúng format GitHub Markdown)
            let cl_y = 472 - sy;
            let raw_changelog = crate::updater::CHANGELOG_BODY.lock().unwrap().clone();
            let changelog_md = if raw_changelog.is_empty() {
                "Đang tải nhật ký thay đổi từ GitHub...".to_string()
            } else {
                crate::updater::extract_whats_new_markdown(&raw_changelog)
            };

            let max_text_w = (card_w - 40) as f32;
            let wrapped_lines = layout_markdown_changelog(
                graphics,
                &changelog_md,
                max_text_w,
                font_desc,
                font_tab,
                font_bold,
            );
            let content_h: i32 = wrapped_lines.iter().map(|l| l.height).sum();
            let cl_h = (42 + content_h + 18).max(96);
            CHANGELOG_CARD_HEIGHT.store(cl_h, Ordering::SeqCst);

            gdiplus_draw_rounded_card(graphics, card_x, cl_y, card_w, cl_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_section, "CÓ GÌ MỚI", left_text, cl_y + 16, ARGB_STATUS_MUTED, false);

            let mut log_y = cl_y + 42;
            for line in &wrapped_lines {
                if log_y + line.height >= 0 && log_y <= 590 {
                    draw_markdown_line(
                        graphics,
                        line,
                        left_text as f32,
                        log_y as f32,
                        font_desc,
                        font_tab,
                        font_bold,
                    );
                }
                log_y += line.height;
            }
        } else if page == 4 {
            // Card 3 tùy chọn hỗ trợ soạn thảo (cao 214px, y = 86..300)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, 214, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Tự động viết hoa đầu dòng
            draw_gdip_text(graphics, font_bold, "Tự động viết hoa đầu dòng", left_text, 100 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Viết hoa chữ cái đầu tiên khi mở đầu dòng mới", left_text, 124 - sy, ARGB_TEXT_MUTED, false);
            let caps_line_p = AUTO_CAPS_LINE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 106 - sy, caps_line_p);

            gdiplus_draw_line(graphics, left_text, 158 - sy, right_ctrl, 158 - sy, ARGB_DIVIDER, 1.0);

            // 2. Tự động viết hoa sau dấu chấm
            draw_gdip_text(graphics, font_bold, "Tự động viết hoa sau dấu chấm", left_text, 172 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Viết hoa chữ cái đầu tiên sau các dấu ngắt câu (. ? !)", left_text, 196 - sy, ARGB_TEXT_MUTED, false);
            let caps_sent_p = AUTO_CAPS_SENTENCE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 178 - sy, caps_sent_p);

            gdiplus_draw_line(graphics, left_text, 230 - sy, right_ctrl, 230 - sy, ARGB_DIVIDER, 1.0);

            // 3. Tự động chấm câu khi xuống dòng
            draw_gdip_text(graphics, font_bold, "Tự động chấm câu khi xuống dòng", left_text, 244 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Thêm dấu chấm nếu chưa có khi nhấn Enter hoặc gửi", left_text, 268 - sy, ARGB_TEXT_MUTED, false);
            let period_enter_p = AUTO_PERIOD_ENTER_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 250 - sy, period_enter_p);
        } else if page == 5 {
            let is_switch_enabled = {
                let state = GLOBAL_STATE.lock().unwrap();
                state.config.switch_key_enabled
            };

            let anim1_p = BROWSER_INPUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim1_ease = 1.0 - (1.0 - anim1_p).powi(3);

            let card1_h = (68.0 + 64.0 * anim1_ease).round() as i32;
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, card1_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            // 1. Tương thích trình duyệt
            draw_gdip_text(graphics, font_bold, "Tương thích trình duyệt", left_text, 98 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Khắc phục lỗi gõ trên thanh địa chỉ và gợi ý trình duyệt", left_text, 122 - sy, ARGB_TEXT_MUTED, false);
            let compat_p = BROWSER_COMPAT_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 104 - sy, compat_p);

            if anim1_ease > 0.02 {
                let alpha_u8 = (255.0 * anim1_ease).clamp(0.0, 255.0) as u32;
                let divider_color = (alpha_u8 << 24) | (ARGB_DIVIDER & 0x00FFFFFF);
                gdiplus_draw_line(graphics, left_text, 146 - sy, right_ctrl, 146 - sy, divider_color, 1.0);

                let is_focused = BROWSER_INPUT_FOCUSED.load(Ordering::SeqCst);
                let box_border = if is_focused { ARGB_WHITE } else { ARGB_CARD_BORDER };
                let box_border_color = (alpha_u8 << 24) | (box_border & 0x00FFFFFF);
                let box_bg_color = (alpha_u8 << 24) | (ARGB_PILL_TRACK & 0x00FFFFFF);
                let box_y = 158 - sy;
                let box_w = card_w - 40;
                let box_h = 42;

                gdiplus_draw_rounded_card(graphics, left_text, box_y, box_w, box_h, 6, box_bg_color, box_border_color, 1.0);

                let browser_apps_text = {
                    let state = GLOBAL_STATE.lock().unwrap();
                    state.config.browser_apps.clone()
                };

                let display_text = if is_focused {
                    format!("{}|", browser_apps_text)
                } else if browser_apps_text.is_empty() {
                    "browser1.exe, browser2.exe, browser3.exe".to_string()
                } else {
                    browser_apps_text.clone()
                };

                let text_color = if !is_focused && browser_apps_text.is_empty() {
                    (alpha_u8 << 24) | (ARGB_STATUS_MUTED & 0x00FFFFFF)
                } else {
                    (alpha_u8 << 24) | (ARGB_TEXT_PRIMARY & 0x00FFFFFF)
                };
                draw_gdip_text_centered(graphics, font_desc, &display_text, left_text + 8, box_y, box_w - 16, box_h, text_color);
            }

            // 2. Tắt phím tắt tạm thời (chỉ hoạt động nếu phím tắt chuyển đổi được bật)
            let card2_y = 86 + card1_h + 14 - sy;
            let anim2_p = PAUSE_SHORTCUT_ANIM.load(Ordering::SeqCst) as f32 / 1000.0;
            let anim2_ease = 1.0 - (1.0 - anim2_p).powi(3);
            let card2_h = (68.0 + 64.0 * anim2_ease).round() as i32;

            gdiplus_draw_rounded_card(graphics, card_x, card2_y, card_w, card2_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            let (c2_title_color, c2_desc_color) = if is_switch_enabled {
                (ARGB_TEXT_PRIMARY, ARGB_TEXT_MUTED)
            } else {
                (ARGB_STATUS_MUTED, 0xFF454550)
            };
            draw_gdip_text(graphics, font_bold, "Tắt phím tắt tạm thời", left_text, card2_y + 12, c2_title_color, false);
            draw_gdip_text(graphics, font_desc, "Tạm dừng phím tắt chuyển đổi trong các ứng dụng được chỉ định", left_text, card2_y + 36, c2_desc_color, false);

            let pause_p = if is_switch_enabled {
                PAUSE_SHORTCUT_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0
            } else {
                0.0
            };
            draw_animated_switch(graphics, right_ctrl - 50, card2_y + 18, pause_p);

            if is_switch_enabled && anim2_ease > 0.02 {
                let alpha_u8 = (255.0 * anim2_ease).clamp(0.0, 255.0) as u32;
                let divider_color = (alpha_u8 << 24) | (ARGB_DIVIDER & 0x00FFFFFF);
                gdiplus_draw_line(graphics, left_text, card2_y + 60, right_ctrl, card2_y + 60, divider_color, 1.0);

                let is_focused = PAUSE_SHORTCUT_INPUT_FOCUSED.load(Ordering::SeqCst);
                let box_border = if is_focused { ARGB_WHITE } else { ARGB_CARD_BORDER };
                let box_border_color = (alpha_u8 << 24) | (box_border & 0x00FFFFFF);
                let box_bg_color = (alpha_u8 << 24) | (ARGB_PILL_TRACK & 0x00FFFFFF);
                let box_y = card2_y + 72;
                let box_w = card_w - 40;
                let box_h = 42;

                gdiplus_draw_rounded_card(graphics, left_text, box_y, box_w, box_h, 6, box_bg_color, box_border_color, 1.0);

                let pause_apps_text = {
                    let state = GLOBAL_STATE.lock().unwrap();
                    state.config.pause_shortcut_apps.clone()
                };

                let display_text = if is_focused {
                    format!("{}|", pause_apps_text)
                } else if pause_apps_text.is_empty() {
                    "game1.exe, game2.exe, game3.exe".to_string()
                } else {
                    pause_apps_text.clone()
                };

                let text_color = if !is_focused && pause_apps_text.is_empty() {
                    (alpha_u8 << 24) | (ARGB_STATUS_MUTED & 0x00FFFFFF)
                } else {
                    (alpha_u8 << 24) | (ARGB_TEXT_PRIMARY & 0x00FFFFFF)
                };
                draw_gdip_text_centered(graphics, font_desc, &display_text, left_text + 8, box_y, box_w - 16, box_h, text_color);
            }

            // 3. Ghi nhớ trạng thái theo ứng dụng
            let card3_y = card2_y + card2_h + 14;
            let card3_h = 68;
            gdiplus_draw_rounded_card(graphics, card_x, card3_y, card_w, card3_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            draw_gdip_text(graphics, font_bold, "Ghi nhớ trạng thái theo ứng dụng", left_text, card3_y + 12, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Tự động khôi phục chế độ E / V riêng cho từng cửa sổ ứng dụng", left_text, card3_y + 36, ARGB_TEXT_MUTED, false);
            let remember_p = REMEMBER_APP_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, card3_y + 18, remember_p);

            // 4. Chế độ nerd (Crash log + popup ở lần mở tiếp theo)
            let card4_y = card3_y + card3_h + 14;
            let card4_h = 68;
            gdiplus_draw_rounded_card(graphics, card_x, card4_y, card_w, card4_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Chế độ nerd", left_text, card4_y + 12, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Ghi lại log mỗi lần crash và hiện popup ở lần mở tiếp theo", left_text, card4_y + 36, ARGB_TEXT_MUTED, false);
            let nerd_p = NERD_MODE_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, card4_y + 18, nerd_p);
        } else if page == 6 {
            // TRANG RIÊNG: GÕ TẮT
            // Card 1: Bật gõ tắt (y = 86..158, h = 72)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, 72, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Bật gõ tắt", left_text, 98 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Tự động mở rộng từ viết tắt khi ngắt từ", left_text, 122 - sy, ARGB_TEXT_MUTED, false);
            let macro_progress = MACRO_ENABLED_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 104 - sy, macro_progress);

            // Card 2: Thêm từ viết tắt (y = 170..304, h = 134)
            gdiplus_draw_rounded_card(graphics, card_x, 170 - sy, card_w, 134, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Thêm từ viết tắt", left_text, 182 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Nhập từ viết tắt và nội dung thay thế", left_text, 206 - sy, ARGB_TEXT_MUTED, false);
            gdiplus_draw_line(graphics, left_text, 236 - sy, right_ctrl, 236 - sy, ARGB_DIVIDER, 1.0);

            let key_focused = MACRO_KEY_FOCUSED.load(Ordering::SeqCst);
            let val_focused = MACRO_VAL_FOCUSED.load(Ordering::SeqCst);
            let blink_on = CARET_BLINK_ON.load(Ordering::SeqCst);
            let key_text = MACRO_KEY_TEXT.lock().unwrap().clone();
            let val_text = MACRO_VAL_TEXT.lock().unwrap().clone();

            let key_border = if key_focused { ARGB_WHITE } else { ARGB_CARD_BORDER };
            let val_border = if val_focused { ARGB_WHITE } else { ARGB_CARD_BORDER };

            let key_cur = MACRO_KEY_CURSOR.load(Ordering::SeqCst);
            let val_cur = MACRO_VAL_CURSOR.load(Ordering::SeqCst);

            let format_scrolled_input = |text: &str, cur: usize, focused: bool, placeholder: &str, max_w: f32| -> String {
                if !focused && text.is_empty() {
                    return placeholder.to_string();
                }
                let chars: Vec<char> = text.chars().collect();
                let c = cur.min(chars.len());
                let mut with_caret: Vec<char> = Vec::with_capacity(chars.len() + 1);
                with_caret.extend_from_slice(&chars[..c]);
                if focused {
                    with_caret.push(if blink_on { '|' } else { ' ' });
                }
                with_caret.extend_from_slice(&chars[c..]);
                let caret_pos = if focused { c + 1 } else { c };
                let mut start = 0usize;
                while start < caret_pos {
                    let prefix: String = with_caret[start..caret_pos].iter().collect();
                    if measure_gdip_text_width(graphics, font_desc, &prefix) <= max_w - 6.0 {
                        break;
                    }
                    start += 1;
                }
                let mut end = with_caret.len();
                while end > caret_pos {
                    let slice: String = with_caret[start..end].iter().collect();
                    if measure_gdip_text_width(graphics, font_desc, &slice) <= max_w {
                        break;
                    }
                    end -= 1;
                }
                with_caret[start..end].iter().collect()
            };

            gdiplus_draw_rounded_card(graphics, left_text, 248 - sy, 120, 40, 6, ARGB_PILL_TRACK, key_border, 1.0);
            let key_disp = format_scrolled_input(&key_text, key_cur, key_focused, "Từ tắt", 104.0);
            let key_col = if !key_focused && key_text.is_empty() { ARGB_STATUS_MUTED } else { ARGB_TEXT_PRIMARY };
            draw_gdip_text(graphics, font_desc, &key_disp, left_text + 8, 258 - sy, key_col, false);

            let val_x = left_text + 128;
            let val_w = (right_ctrl - 76) - val_x;
            gdiplus_draw_rounded_card(graphics, val_x, 248 - sy, val_w, 40, 6, ARGB_PILL_TRACK, val_border, 1.0);
            let val_disp = format_scrolled_input(&val_text, val_cur, val_focused, "Nội dung thay thế", (val_w - 16) as f32);
            let val_col = if !val_focused && val_text.is_empty() { ARGB_STATUS_MUTED } else { ARGB_TEXT_PRIMARY };
            draw_gdip_text(graphics, font_desc, &val_disp, val_x + 8, 258 - sy, val_col, false);

            let add_bg = if hover_id == 52 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
            gdiplus_draw_rounded_card(graphics, right_ctrl - 68, 248 - sy, 68, 40, 6, add_bg, add_bg, 1.0);
            draw_gdip_text_centered(graphics, font_tab, "Thêm", right_ctrl - 68, 248 - sy, 68, 40, ARGB_TEXT_DARK);

            // Card 3: Danh sách từ viết tắt (y = 316..) với animation chiều cao + fade-in
            draw_gdip_text(graphics, font_section, "DANH SÁCH TỪ VIẾT TẮT", card_x + 4, 322 - sy, ARGB_STATUS_MUTED, false);
            let list_h = MACRO_LIST_HEIGHT_ANIM.load(Ordering::SeqCst) as i32;
            gdiplus_draw_rounded_card(graphics, card_x, 346 - sy, card_w, list_h, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            if config.macros.is_empty() {
                draw_gdip_text(graphics, font_desc, "Chưa có từ viết tắt nào.", left_text, 360 - sy, ARGB_TEXT_MUTED, false);
            } else {
                let item_progs = MACRO_ITEM_PROGRESS.lock().unwrap().clone();
                let item_apps = MACRO_ITEM_APPEAR.lock().unwrap().clone();
                for (i, m) in config.macros.iter().enumerate() {
                    let app_p = item_apps.get(i).copied().unwrap_or(1000) as f32 / 1000.0;
                    let ease_app = 1.0 - (1.0 - app_p).powi(3);
                    let slide_y = ((1.0 - ease_app) * 10.0).round() as i32;
                    let alpha_u8 = (255.0 * ease_app).clamp(0.0, 255.0) as u32;
                    let with_alpha = |c: u32| -> u32 {
                        let orig_a = (c >> 24) & 0xFF;
                        let final_a = (orig_a * alpha_u8) / 255;
                        (final_a << 24) | (c & 0x00FFFFFF)
                    };

                    let row_y = 354 + (i as i32) * 48 + slide_y;
                    if i > 0 {
                        gdiplus_draw_line(graphics, left_text, row_y - 4 - sy, right_ctrl, row_y - 4 - sy, with_alpha(ARGB_DIVIDER), 1.0);
                    }
                    let label_raw = format!("{}  →  {}", m.key, m.value);
                    let max_label_w = ((right_ctrl - 98) - left_text).max(80) as f32;
                    let label = truncate_text_to_width(graphics, font_desc, &label_raw, max_label_w);
                    let text_col = if config.macro_enabled && m.enabled { ARGB_TEXT_PRIMARY } else { ARGB_TEXT_MUTED };
                    draw_gdip_text(graphics, font_desc, &label, left_text, row_y + 10 - sy, with_alpha(text_col), false);

                    let item_p = if config.macro_enabled {
                        item_progs.get(i).copied().unwrap_or(if m.enabled { 1000 } else { 0 }) as f32 / 1000.0
                    } else {
                        0.0
                    };
                    draw_animated_switch(graphics, right_ctrl - 86, row_y + 6 - sy, item_p);

                    let del_bg = if hover_id == 400 + (i as i32) { 0xFF3A2428 } else { ARGB_PILL_TRACK };
                    gdiplus_draw_rounded_card(graphics, right_ctrl - 30, row_y + 6 - sy, 30, 30, 6, with_alpha(del_bg), with_alpha(ARGB_CARD_BORDER), 1.0);
                    draw_gdip_text_centered(graphics, font_desc, "×", right_ctrl - 30, row_y + 6 - sy, 30, 30, with_alpha(ARGB_TEXT_MUTED));
                }
            }
        } else if page == 7 {
            // === TRANG 7: CÔNG CỤ CHUYỂN MÃ (HOYUKEY TOOLKIT) ===
            let inner_w = card_w - 40;
            let seg_w = 276;
            let seg_x = right_ctrl - seg_w;
            let seg_item = seg_w / 3;
            let charset_labels = ["Unicode", "TCVN3", "VNI-Win"];
            let charsets = [Charset::Unicode, Charset::Tcvn3, Charset::VniWindows];

            // Card 1: Bảng mã nguồn / đích + Đảo bảng mã (y = 86..238)
            gdiplus_draw_rounded_card(graphics, card_x, 86 - sy, card_w, 152, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);

            draw_gdip_text(graphics, font_bold, "Nguồn", left_text, 106 - sy, ARGB_TEXT_PRIMARY, false);
            gdiplus_draw_rounded_card(graphics, seg_x, 98 - sy, seg_w, 36, 8, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
            for i in 0..3 {
                let bx = seg_x + (i as i32) * seg_item + 3;
                let bw = seg_item - 6;
                let active = config.toolkit_src_charset == charsets[i];
                let bg = if active {
                    ARGB_WHITE
                } else if hover_id == 80 + i as i32 {
                    ARGB_CARD_HOVER
                } else {
                    0x00000000
                };
                if active || hover_id == 80 + i as i32 {
                    gdiplus_draw_rounded_card(graphics, bx, 101 - sy, bw, 30, 6, bg, 0, 0.0);
                }
                let col = if active { ARGB_TEXT_DARK } else { ARGB_TEXT_MUTED };
                draw_gdip_text_centered(graphics, font_desc, charset_labels[i], bx, 101 - sy, bw, 30, col);
            }

            draw_gdip_text(graphics, font_bold, "Đích", left_text, 152 - sy, ARGB_TEXT_PRIMARY, false);
            gdiplus_draw_rounded_card(graphics, seg_x, 144 - sy, seg_w, 36, 8, ARGB_PILL_TRACK, ARGB_CARD_BORDER, 1.0);
            for i in 0..3 {
                let bx = seg_x + (i as i32) * seg_item + 3;
                let bw = seg_item - 6;
                let active = config.toolkit_dst_charset == charsets[i];
                let bg = if active {
                    ARGB_WHITE
                } else if hover_id == 83 + i as i32 {
                    ARGB_CARD_HOVER
                } else {
                    0x00000000
                };
                if active || hover_id == 83 + i as i32 {
                    gdiplus_draw_rounded_card(graphics, bx, 147 - sy, bw, 30, 6, bg, 0, 0.0);
                }
                let col = if active { ARGB_TEXT_DARK } else { ARGB_TEXT_MUTED };
                draw_gdip_text_centered(graphics, font_desc, charset_labels[i], bx, 147 - sy, bw, 30, col);
            }

            let swap_bg = if hover_id == 86 { ARGB_CARD_HOVER } else { ARGB_PILL_TRACK };
            gdiplus_draw_rounded_card(graphics, left_text, 192 - sy, inner_w, 34, 8, swap_bg, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text_centered(graphics, font_desc, "⇄  Đảo bảng mã (Nguồn ↔ Đích)", left_text, 192 - sy, inner_w, 34, ARGB_TEXT_PRIMARY);

            // Card 2: Tùy chọn xử lý (4 nút bật/tắt kết hợp đồng bộ, y = 252..344)
            gdiplus_draw_rounded_card(graphics, card_x, 252 - sy, card_w, 92, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Tùy chọn xử lý", left_text, 265 - sy, ARGB_TEXT_PRIMARY, false);
            let opt_labels = ["CHỮ HOA", "chữ thường", "Đầu Từ", "Bỏ dấu"];
            let opt_active = [
                config.toolkit_case_mode == CaseMode::Upper,
                config.toolkit_case_mode == CaseMode::Lower,
                config.toolkit_case_mode == CaseMode::Title,
                config.toolkit_strip_marks,
            ];
            let btn_w = (inner_w - 18) / 4;
            for i in 0..4 {
                let bx = left_text + (i as i32) * (btn_w + 6);
                let active = opt_active[i];
                let bg = if active {
                    ARGB_WHITE
                } else if hover_id == 87 + i as i32 {
                    ARGB_CARD_HOVER
                } else {
                    ARGB_PILL_TRACK
                };
                let border = if active { ARGB_WHITE } else { ARGB_CARD_BORDER };
                gdiplus_draw_rounded_card(graphics, bx, 294 - sy, btn_w, 36, 8, bg, border, 1.0);
                let col = if active { ARGB_TEXT_DARK } else { ARGB_TEXT_MUTED };
                draw_gdip_text_centered(graphics, font_desc, opt_labels[i], bx, 294 - sy, btn_w, 36, col);
            }

            // Card 3: Phím tắt nhanh Ctrl+Shift+F6 (y = 358..428)
            gdiplus_draw_rounded_card(graphics, card_x, 358 - sy, card_w, 70, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text(graphics, font_bold, "Phím tắt Ctrl + Shift + F6", left_text, 372 - sy, ARGB_TEXT_PRIMARY, false);
            draw_gdip_text(graphics, font_desc, "Chuyển mã nhanh Clipboard ở mọi ứng dụng", left_text, 396 - sy, ARGB_TEXT_MUTED, false);
            let sc_p = TOOLKIT_SHORTCUT_PROGRESS.load(Ordering::SeqCst) as f32 / 1000.0;
            draw_animated_switch(graphics, right_ctrl - 50, 380 - sy, sc_p);

            // Card 4: Thực hiện (y = 442..554)
            gdiplus_draw_rounded_card(graphics, card_x, 442 - sy, card_w, 112, 10, ARGB_CARD_BG, ARGB_CARD_BORDER, 1.0);
            let clip_bg = if hover_id == 93 { ARGB_WHITE_HOVER } else { ARGB_WHITE };
            gdiplus_draw_rounded_card(graphics, left_text, 454 - sy, inner_w, 40, 8, clip_bg, ARGB_WHITE, 1.0);
            draw_gdip_text_centered(graphics, font_btn, "Chuyển mã Clipboard ngay", left_text, 454 - sy, inner_w, 40, ARGB_TEXT_DARK);

            let file_bg = if hover_id == 94 { ARGB_CARD_HOVER } else { ARGB_PILL_TRACK };
            gdiplus_draw_rounded_card(graphics, left_text, 504 - sy, inner_w, 36, 8, file_bg, ARGB_CARD_BORDER, 1.0);
            draw_gdip_text_centered(graphics, font_desc, "Chuyển mã file văn bản (.txt)...", left_text, 504 - sy, inner_w, 36, ARGB_TEXT_PRIMARY);

            // Trạng thái phản hồi trực tiếp
            let status_msg = TOOLKIT_STATUS_TEXT.lock().unwrap().clone();
            if !status_msg.is_empty() {
                let col = if status_msg.starts_with('✓') { 0xFF4ADE80 } else { ARGB_TEXT_MUTED };
                draw_gdip_text_centered(graphics, font_desc, &status_msg, card_x, 560 - sy, card_w, 24, col);
            }
        }

        // ========================================================
        // 🔙 STICKY HEADER CHO TẤT CẢ CÁC TRANG CON
        // Nút Back tròn đặc màu ARGB_CARD_BG / HOVER cố định ở (card_x, 20)
        // Tiêu đề trang con: FULL VIẾT HOA, nền trong suốt chữ vẽ trực tiếp
        // ========================================================
        let back_bg = if hover_id == 20 { ARGB_CARD_HOVER } else { ARGB_CARD_BG };
        gdiplus_draw_rounded_card(graphics, card_x, 20, 40, 40, 20, back_bg, ARGB_CARD_BORDER, 1.0);
        draw_vector_chevron_left(graphics, card_x + 20, 40, ARGB_TEXT_PRIMARY);

        let sub_title = match page {
            1 => "GÕ TIẾNG VIỆT",
            2 => "HỆ THỐNG & PHÍM TẮT",
            3 => "GIỚI THIỆU & CẬP NHẬT",
            4 => "HỖ TRỢ VIẾT",
            5 => "NÂNG CAO",
            6 => "GÕ TẮT",
            7 => "CÔNG CỤ CHUYỂN MÃ",
            _ => "",
        };
        draw_gdip_text(graphics, font_sub_title, sub_title, card_x + 54, 23, ARGB_TEXT_PRIMARY, false);
    }
}

// ========================================================
// 🎨 CÁC HÀM VẼ ICON VECTOR HIỆN ĐẠI (GDI+ PATH & PENS)
// ========================================================

unsafe fn draw_vector_warning_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.4, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    let fx = cx as f32;
    let fy = cy as f32;

    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathLine(path, fx, fy - 6.0, fx + 6.5, fy + 5.5);
    GdipAddPathLine(path, fx + 6.5, fy + 5.5, fx - 6.5, fy + 5.5);
    GdipClosePathFigure(path);
    GdipDrawPath(graphics, pen, path);
    GdipDeletePath(path);

    GdipDrawLine(graphics, pen, fx, fy - 2.5, fx, fy + 1.0);
    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 0.75, fy + 3.0, 1.5, 1.5);
    GdipDeleteBrush(brush as *mut GpBrush);

    GdipDeletePen(pen);
}


unsafe fn draw_vector_gear_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.6, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    // 1. Lỗ trục tròn ở tâm
    GdipDrawEllipse(graphics, pen, fx - 3.2, fy - 3.2, 6.4, 6.4);

    // 2. Vành bánh răng ngoài với 6 răng khối dập nổi Lucide chuẩn
    let mut gear_path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut gear_path);

    let r_inner = 6.0;
    let r_outer = 9.2;
    let tooth_half = 14.0 * std::f32::consts::PI / 180.0;
    let gap_half = 16.0 * std::f32::consts::PI / 180.0;

    for i in 0..6 {
        let ca = (i as f32) * (std::f32::consts::PI / 3.0);
        let a1 = ca - tooth_half;
        let a2 = ca + tooth_half;
        let a3 = ca + (std::f32::consts::PI / 6.0) - (gap_half / 2.0);
        let a4 = ca + (std::f32::consts::PI / 6.0) + (gap_half / 2.0);

        let p1_x = fx + r_outer * a1.cos();
        let p1_y = fy + r_outer * a1.sin();
        let p2_x = fx + r_outer * a2.cos();
        let p2_y = fy + r_outer * a2.sin();
        let p3_x = fx + r_inner * a3.cos();
        let p3_y = fy + r_inner * a3.sin();
        let p4_x = fx + r_inner * a4.cos();
        let p4_y = fy + r_inner * a4.sin();

        GdipAddPathLine(gear_path, p1_x, p1_y, p2_x, p2_y);
        GdipAddPathLine(gear_path, p2_x, p2_y, p3_x, p3_y);
        GdipAddPathLine(gear_path, p3_x, p3_y, p4_x, p4_y);
    }
    GdipClosePathFigure(gear_path);
    GdipDrawPath(graphics, pen, gear_path);

    GdipDeletePath(gear_path);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_pen_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.6, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    let fx = cx as f32;
    let fy = cy as f32;
    // Vẽ biểu tượng chiếc bút nghiêng thanh lịch
    GdipDrawLine(graphics, pen, fx - 6.0, fy + 6.0, fx - 3.0, fy + 6.0);
    GdipDrawLine(graphics, pen, fx - 6.0, fy + 6.0, fx - 6.0, fy + 3.0);
    GdipDrawLine(graphics, pen, fx - 6.0, fy + 3.0, fx + 3.0, fy - 6.0);
    GdipDrawLine(graphics, pen, fx - 3.0, fy + 6.0, fx + 6.0, fy - 3.0);
    GdipDrawLine(graphics, pen, fx + 3.0, fy - 6.0, fx + 6.0, fy - 3.0);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_book_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.6, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    let fx = cx as f32;
    let fy = cy as f32;
    // Khung quyển sổ (12x14) + gáy sổ + 2 dòng chữ
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    if !path.is_null() {
        GdipAddPathLine(path, fx - 5.5, fy - 7.0, fx + 5.5, fy - 7.0);
        GdipAddPathLine(path, fx + 5.5, fy - 7.0, fx + 5.5, fy + 7.0);
        GdipAddPathLine(path, fx + 5.5, fy + 7.0, fx - 5.5, fy + 7.0);
        GdipClosePathFigure(path);
        GdipDrawPath(graphics, pen, path);
        GdipDeletePath(path);
    }
    GdipDrawLine(graphics, pen, fx - 2.5, fy - 7.0, fx - 2.5, fy + 7.0);
    GdipDrawLine(graphics, pen, fx + 0.2, fy - 2.5, fx + 3.2, fy - 2.5);
    GdipDrawLine(graphics, pen, fx + 0.2, fy + 1.5, fx + 3.2, fy + 1.5);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_chevron_left(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);

    let fx = cx as f32;
    let fy = cy as f32;
    GdipAddPathLine(path, fx + 2.5, fy - 6.5, fx - 3.5, fy);
    GdipAddPathLine(path, fx - 3.5, fy, fx + 2.5, fy + 6.5);

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 2.2, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    GdipDrawPath(graphics, pen, path);

    GdipDeletePen(pen);
    GdipDeletePath(path);
}

unsafe fn draw_vector_chevron_right(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);

    let fx = cx as f32;
    let fy = cy as f32;
    GdipAddPathLine(path, fx - 2.5, fy - 5.5, fx + 2.5, fy);
    GdipAddPathLine(path, fx + 2.5, fy, fx - 2.5, fy + 5.5);

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 2.0, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipSetPenLineJoin(pen, LineJoinRound);

    GdipDrawPath(graphics, pen, path);

    GdipDeletePen(pen);
    GdipDeletePath(path);
}

unsafe fn draw_vector_keyboard_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let path = create_rounded_path(fx - 11.0, fy - 8.0, 22.0, 16.0, 3.0);
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.5, UnitPixel, &mut pen);
    GdipDrawPath(graphics, pen, path);
    GdipDeletePath(path);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 7.0, fy - 4.5, 2.0, 2.0);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 2.0, fy - 4.5, 2.0, 2.0);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx + 3.0, fy - 4.5, 2.0, 2.0);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 5.0, fy - 1.0, 2.0, 2.0);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx + 1.0, fy - 1.0, 2.0, 2.0);

    let mut space_path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut space_path);
    GdipAddPathLine(space_path, fx - 5.0, fy + 3.5, fx + 5.0, fy + 3.5);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipDrawPath(graphics, pen, space_path);
    GdipDeletePath(space_path);

    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_sliders_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.5, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);

    GdipDrawLine(graphics, pen, fx - 9.0, fy - 5.5, fx + 9.0, fy - 5.5);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 6.0, fy - 8.0, 5.0, 5.0);

    GdipDrawLine(graphics, pen, fx - 9.0, fy, fx + 9.0, fy);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx + 1.0, fy - 2.5, 5.0, 5.0);

    GdipDrawLine(graphics, pen, fx - 9.0, fy + 5.5, fx + 9.0, fy + 5.5);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 4.0, fy + 3.0, 5.0, 5.0);

    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_info_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.5, UnitPixel, &mut pen);
    GdipDrawEllipse(graphics, pen, fx - 9.0, fy - 9.0, 18.0, 18.0);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);
    GdipFillEllipse(graphics, brush as *mut GpBrush, fx - 1.2, fy - 5.2, 2.4, 2.4);

    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipDrawLine(graphics, pen, fx, fy - 1.5, fx, fy + 4.5);

    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeletePen(pen);
}

unsafe fn draw_vector_search_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.8, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);

    // Kính lúp: Vòng tròn bán kính ~5.0px (tâm hơi lệch lên góc trái)
    GdipDrawEllipse(graphics, pen, fx - 7.0, fy - 7.0, 10.0, 10.0);
    // Cán kính: Đường chéo xiên 45 độ góc dưới phải
    GdipDrawLine(graphics, pen, fx + 1.0, fy + 1.0, fx + 6.0, fy + 6.0);

    GdipDeletePen(pen);
}

unsafe fn draw_vector_close_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    let fx = cx as f32;
    let fy = cy as f32;

    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, 1.6, UnitPixel, &mut pen);
    if pen.is_null() {
        return;
    }
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);

    let r = 4.0;
    GdipDrawLine(graphics, pen, fx - r, fy - r, fx + r, fy + r);
    GdipDrawLine(graphics, pen, fx + r, fy - r, fx - r, fy + r);

    GdipDeletePen(pen);
}

unsafe fn draw_animated_switch(
    graphics: *mut GpGraphics,
    x: i32,
    y: i32,
    progress: f32,
) {
    let w = 50;
    let h = 28;
    let radius = 14;

    let r_track = (24.0 + (255.0 - 24.0) * progress).round() as u32;
    let g_track = (24.0 + (255.0 - 24.0) * progress).round() as u32;
    let b_track = (27.0 + (255.0 - 27.0) * progress).round() as u32;
    let color_track = 0xFF000000 | (r_track << 16) | (g_track << 8) | b_track;

    let r_border = (63.0 + (255.0 - 63.0) * progress).round() as u32;
    let g_border = (63.0 + (255.0 - 63.0) * progress).round() as u32;
    let b_border = (70.0 + (255.0 - 70.0) * progress).round() as u32;
    let color_border = 0xFF000000 | (r_border << 16) | (g_border << 8) | b_border;

    gdiplus_draw_rounded_card(graphics, x, y, w, h, radius, color_track, color_border, 1.0);

    let knob_diameter = 22.0;
    let knob_min_x = x as f32 + 3.0;
    let knob_max_x = (x + w) as f32 - knob_diameter - 3.0;
    let knob_curr_x = knob_min_x + (knob_max_x - knob_min_x) * progress;
    let knob_y = y as f32 + 3.0;

    let r_knob = (250.0 + (9.0 - 250.0) * progress).round() as u32;
    let g_knob = (250.0 + (9.0 - 250.0) * progress).round() as u32;
    let b_knob = (250.0 + (12.0 - 250.0) * progress).round() as u32;
    let color_knob = 0xFF000000 | (r_knob << 16) | (g_knob << 8) | b_knob;

    gdiplus_fill_ellipse(graphics, knob_curr_x, knob_y, knob_diameter, knob_diameter, color_knob);
}

unsafe fn draw_animated_tabs(
    graphics: *mut GpGraphics,
    x: i32,
    y: i32,
    tabs: &[&str],
    tab_w: i32,
    tab_h: i32,
    progress: f32,
    font: *mut GpFont,
    enabled: bool,
    alpha_u8: u8,
) {
    if alpha_u8 == 0 || tabs.is_empty() {
        return;
    }
    let count = tabs.len() as i32;
    let total_w = tab_w * count + 8;
    let total_h = tab_h + 8;

    let apply_alpha = |c: u32| -> u32 {
        let orig_a = (c >> 24) & 0xFF;
        let final_a = (orig_a * alpha_u8 as u32) / 255;
        (final_a << 24) | (c & 0x00FFFFFF)
    };

    let track_bg = if enabled { ARGB_PILL_TRACK } else { 0xFF18181C };
    let border_color = if enabled { ARGB_CARD_BORDER } else { 0xFF24242A };
    gdiplus_draw_rounded_card(graphics, x, y, total_w, total_h, 8, apply_alpha(track_bg), apply_alpha(border_color), 1.0);

    let pill_curr_x = (x + 4) as f32 + ((tab_w * (count - 1)) as f32) * progress;
    let pill_y = y + 4;

    let pill_bg = if enabled { ARGB_WHITE } else { 0xFF2A2A32 };
    let pill_border = if enabled { ARGB_WHITE } else { 0xFF2A2A32 };
    gdiplus_draw_rounded_card(graphics, pill_curr_x.round() as i32, pill_y, tab_w, tab_h, 6, apply_alpha(pill_bg), apply_alpha(pill_border), 1.0);

    let active_idx = (progress * ((count - 1) as f32)).round() as usize;
    for (i, label) in tabs.iter().enumerate() {
        let is_active = i == active_idx;
        let color = if enabled {
            if is_active { ARGB_TEXT_DARK } else { ARGB_TEXT_MUTED }
        } else if is_active {
            ARGB_STATUS_MUTED
        } else {
            0xFF454550
        };
        draw_gdip_text_centered(
            graphics,
            font,
            label,
            x + 4 + (i as i32) * tab_w,
            y + 4,
            tab_w,
            tab_h,
            apply_alpha(color),
        );
    }
}

unsafe fn create_rounded_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    let d = r * 2.0;

    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathLine(path, x + r, y, x + w - r, y);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathLine(path, x + w, y + r, x + w, y + h - r);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathLine(path, x + w - r, y + h, x + r, y + h);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipAddPathLine(path, x, y + h - r, x, y + r);

    GdipClosePathFigure(path);
    path
}

unsafe fn gdiplus_draw_rounded_card(
    graphics: *mut GpGraphics,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    bg_argb: u32,
    border_argb: u32,
    border_width: f32,
) {
    let path = create_rounded_path(x as f32, y as f32, w as f32, h as f32, radius as f32);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(bg_argb, &mut brush);
    GdipFillPath(graphics, brush as *mut GpBrush, path);
    GdipDeleteBrush(brush as *mut GpBrush);

    if border_width > 0.0 {
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(border_argb, border_width, UnitPixel, &mut pen);
        GdipDrawPath(graphics, pen, path);
        GdipDeletePen(pen);
    }

    GdipDeletePath(path);
}

unsafe fn gdiplus_fill_ellipse(
    graphics: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    bg_argb: u32,
) {
    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(bg_argb, &mut brush);
    GdipFillEllipse(graphics, brush as *mut GpBrush, x, y, w, h);
    GdipDeleteBrush(brush as *mut GpBrush);
}

unsafe fn gdiplus_draw_line(
    graphics: *mut GpGraphics,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color_argb: u32,
    width: f32,
) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color_argb, width, UnitPixel, &mut pen);
    GdipDrawLineI(graphics, pen, x1, y1, x2, y2);
    GdipDeletePen(pen);
}

unsafe fn gdiplus_draw_image(
    graphics: *mut GpGraphics,
    dest_x: i32,
    dest_y: i32,
    dest_w: i32,
    dest_h: i32,
    bytes: &[u8],
    src_w: i32,
    src_h: i32,
) {
    const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E200B;
    let mut bitmap: *mut GpBitmap = null_mut();
    GdipCreateBitmapFromScan0(
        src_w,
        src_h,
        src_w * 4,
        PIXEL_FORMAT_32BPP_PARGB,
        bytes.as_ptr() as _,
        &mut bitmap,
    );
    if !bitmap.is_null() {
        GdipDrawImageRectRectI(
            graphics,
            bitmap as *mut GpImage,
            dest_x,
            dest_y,
            dest_w,
            dest_h,
            0,
            0,
            src_w,
            src_h,
            UnitPixel,
            null_mut(),
            0,
            null_mut(),
        );
        GdipDisposeImage(bitmap as *mut GpImage);
    }
}

unsafe fn gdiplus_draw_image_alpha(
    graphics: *mut GpGraphics,
    dest_x: i32,
    dest_y: i32,
    dest_w: i32,
    dest_h: i32,
    bytes: &[u8],
    src_w: i32,
    src_h: i32,
    alpha: f32,
) {
    if alpha <= 0.01 {
        return;
    }
    const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E200B;
    let mut bitmap: *mut GpBitmap = null_mut();
    GdipCreateBitmapFromScan0(
        src_w,
        src_h,
        src_w * 4,
        PIXEL_FORMAT_32BPP_PARGB,
        bytes.as_ptr() as _,
        &mut bitmap,
    );
    if bitmap.is_null() {
        return;
    }

    if (alpha - 1.0).abs() < 0.01 {
        GdipDrawImageRectRectI(
            graphics,
            bitmap as *mut GpImage,
            dest_x,
            dest_y,
            dest_w,
            dest_h,
            0,
            0,
            src_w,
            src_h,
            UnitPixel,
            null_mut(),
            0,
            null_mut(),
        );
    } else {
        let mut image_attr: *mut GpImageAttributes = null_mut();
        GdipCreateImageAttributes(&mut image_attr);

        let mut cm: ColorMatrix = std::mem::zeroed();
        cm.m[0] = 1.0;
        cm.m[6] = 1.0;
        cm.m[12] = 1.0;
        cm.m[18] = alpha.clamp(0.0, 1.0);
        cm.m[24] = 1.0;

        GdipSetImageAttributesColorMatrix(
            image_attr,
            ColorAdjustTypeDefault,
            1,
            &cm,
            null_mut(),
            ColorMatrixFlagsDefault,
        );

        GdipDrawImageRectRectI(
            graphics,
            bitmap as *mut GpImage,
            dest_x,
            dest_y,
            dest_w,
            dest_h,
            0,
            0,
            src_w,
            src_h,
            UnitPixel,
            image_attr,
            0,
            null_mut(),
        );

        GdipDisposeImageAttributes(image_attr);
    }

    GdipDisposeImage(bitmap as *mut GpImage);
}

unsafe fn _gdiplus_draw_card_glow(
    graphics: *mut GpGraphics,
    card_x: i32,
    card_y: i32,
    card_w: i32,
    card_h: i32,
    radius: i32,
    color_rgb: u32,
    alpha: u32,
) {
    if alpha == 0 {
        return;
    }
    let card_path = create_rounded_path(card_x as f32, card_y as f32, card_w as f32, card_h as f32, radius as f32);

    let mut state: u32 = 0;
    GdipSaveGraphics(graphics, &mut state);
    GdipSetClipPath(graphics, card_path, CombineModeIntersect);

    let glow_w = 260;
    let rect = Rect {
        X: card_x,
        Y: card_y,
        Width: glow_w,
        Height: card_h,
    };

    let start_color = (alpha << 24) | (color_rgb & 0x00FFFFFF);
    let end_color = color_rgb & 0x00FFFFFF;

    let mut line_brush: *mut GpLineGradient = null_mut();
    GdipCreateLineBrushFromRectI(
        &rect,
        start_color,
        end_color,
        LinearGradientModeHorizontal,
        WrapModeClamp,
        &mut line_brush,
    );

    if !line_brush.is_null() {
        GdipFillRectangleI(graphics, line_brush as *mut GpBrush, card_x, card_y, glow_w, card_h);
        GdipDeleteBrush(line_brush as *mut GpBrush);
    }

    GdipRestoreGraphics(graphics, state);
    GdipDeletePath(card_path);
}

unsafe fn create_gdip_font(family: *mut GpFontFamily, size: f32, style: i32) -> *mut GpFont {
    let mut font: *mut GpFont = null_mut();
    GdipCreateFont(family, size, style, UnitPixel, &mut font);
    font
}

unsafe fn draw_gdip_text(
    graphics: *mut GpGraphics,
    font: *mut GpFont,
    text: &str,
    x: i32,
    y: i32,
    color_argb: u32,
    _bold: bool,
) {
    let wide = to_wide(text);
    let rect = RectF {
        X: x as f32,
        Y: y as f32,
        Width: 440.0,
        Height: 36.0,
    };

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);

    GdipDrawString(
        graphics,
        wide.as_ptr(),
        wide.len() as i32 - 1,
        font,
        &rect,
        null_mut(),
        brush as *mut GpBrush,
    );

    GdipDeleteBrush(brush as *mut GpBrush);
}

unsafe fn draw_gdip_text_centered(
    graphics: *mut GpGraphics,
    font: *mut GpFont,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color_argb: u32,
) {
    let wide = to_wide(text);
    let rect = RectF {
        X: x as f32,
        Y: y as f32,
        Width: w as f32,
        Height: h as f32,
    };

    let mut format: *mut GpStringFormat = null_mut();
    GdipCreateStringFormat(0x00001000, 0, &mut format);
    GdipSetStringFormatAlign(format, StringAlignmentCenter);
    GdipSetStringFormatLineAlign(format, StringAlignmentCenter);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);

    GdipDrawString(
        graphics,
        wide.as_ptr(),
        wide.len() as i32 - 1,
        font,
        &rect,
        format,
        brush as *mut GpBrush,
    );

    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeleteStringFormat(format);
}

unsafe fn draw_gdip_text_multiline(
    graphics: *mut GpGraphics,
    font: *mut GpFont,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color_argb: u32,
) {
    let wide = to_wide(text);
    let rect = RectF {
        X: x as f32,
        Y: y as f32,
        Width: w as f32,
        Height: h as f32,
    };

    let mut format: *mut GpStringFormat = null_mut();
    GdipCreateStringFormat(0x00001000, 0, &mut format);
    GdipSetStringFormatAlign(format, StringAlignmentCenter);

    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color_argb, &mut brush);

    GdipDrawString(
        graphics,
        wide.as_ptr(),
        wide.len() as i32 - 1,
        font,
        &rect,
        format,
        brush as *mut GpBrush,
    );

    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeleteStringFormat(format);
}

#[derive(Clone)]
struct MdSpan {
    text: String,
    bold: bool,
    code: bool,
}

struct MdVisualLine {
    spans: Vec<MdSpan>,
    is_heading: bool,
    height: i32,
}

fn parse_md_inline_spans(line: &str, force_bold: bool) -> Vec<MdSpan> {
    let chars: Vec<char> = line.chars().collect();
    let mut spans: Vec<MdSpan> = Vec::new();
    let mut cur = String::new();
    let mut bold = force_bold;
    let mut code = false;
    let mut i = 0;

    let flush = |cur: &mut String, bold: bool, code: bool, spans: &mut Vec<MdSpan>| {
        if !cur.is_empty() {
            spans.push(MdSpan {
                text: std::mem::take(cur),
                bold,
                code,
            });
        }
    };

    while i < chars.len() {
        if !code && i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            // Chỉ toggle ** nếu đang đóng bold hoặc còn cặp ** đóng phía sau
            let has_closing = bold
                || chars[i + 2..]
                    .windows(2)
                    .any(|w| w[0] == '*' && w[1] == '*');
            if has_closing {
                flush(&mut cur, bold, code, &mut spans);
                bold = if force_bold { true } else { !bold };
                i += 2;
                continue;
            }
        }
        if chars[i] == '`' {
            let has_closing = code || chars[i + 1..].contains(&'`');
            if has_closing {
                flush(&mut cur, bold, code, &mut spans);
                code = !code;
                i += 1;
                continue;
            }
        }
        cur.push(chars[i]);
        i += 1;
    }
    flush(&mut cur, bold, code, &mut spans);
    spans
}

unsafe fn create_typographic_format() -> *mut GpStringFormat {
    let mut generic: *mut GpStringFormat = null_mut();
    GdipStringFormatGetGenericTypographic(&mut generic);
    let mut format: *mut GpStringFormat = null_mut();
    if !generic.is_null() {
        GdipCloneStringFormat(generic, &mut format);
    } else {
        GdipCreateStringFormat(0, 0, &mut format);
    }
    if !format.is_null() {
        // StringFormatFlagsMeasureTrailingSpaces (0x0800) | StringFormatFlagsNoWrap (0x1000)
        GdipSetStringFormatFlags(format, 0x00000800 | 0x00001000);
    }
    format
}

unsafe fn measure_gdip_span_width(
    graphics: *mut GpGraphics,
    font: *mut GpFont,
    format: *mut GpStringFormat,
    text: &str,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let wide = to_wide(text);
    let rect = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 4000.0,
        Height: 100.0,
    };
    let mut bound = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    GdipMeasureString(
        graphics,
        wide.as_ptr(),
        wide.len() as i32 - 1,
        font,
        &rect,
        format,
        &mut bound,
        null_mut(),
        null_mut(),
    );
    bound.Width
}

unsafe fn layout_markdown_changelog(
    graphics: *mut GpGraphics,
    md: &str,
    max_width: f32,
    font_regular: *mut GpFont,
    font_bold_inline: *mut GpFont,
    font_heading: *mut GpFont,
) -> Vec<MdVisualLine> {
    let format = create_typographic_format();
    let mut result: Vec<MdVisualLine> = Vec::new();

    for raw_line in md.lines() {
        let trimmed = raw_line.trim_end();
        if trimmed.trim().is_empty() {
            result.push(MdVisualLine {
                spans: Vec::new(),
                is_heading: false,
                height: 10,
            });
            continue;
        }

        let (is_heading, content) = if trimmed.starts_with("### ")
            || trimmed.starts_with("## ")
            || trimmed.starts_with("# ")
        {
            (true, trimmed.trim_start_matches('#').trim())
        } else {
            (false, trimmed)
        };

        let line_h = if is_heading { 26 } else { 22 };
        let parsed_spans = parse_md_inline_spans(content, is_heading);

        // Tách thành từng token (từ / khoảng trắng) giữ nguyên style
        let mut tokens: Vec<MdSpan> = Vec::new();
        for sp in parsed_spans {
            let mut buf = String::new();
            let mut in_space = false;
            for ch in sp.text.chars() {
                let ch_space = ch == ' ' || ch == '\t';
                if !buf.is_empty() && ch_space != in_space {
                    tokens.push(MdSpan {
                        text: std::mem::take(&mut buf),
                        bold: sp.bold,
                        code: sp.code,
                    });
                }
                buf.push(if ch == '\t' { ' ' } else { ch });
                in_space = ch_space;
            }
            if !buf.is_empty() {
                tokens.push(MdSpan {
                    text: buf,
                    bold: sp.bold,
                    code: sp.code,
                });
            }
        }

        let mut cur_line: Vec<MdSpan> = Vec::new();
        let mut cur_w: f32 = 0.0;

        let push_span = |line: &mut Vec<MdSpan>, sp: MdSpan| {
            if let Some(last) = line.last_mut() {
                if last.bold == sp.bold && last.code == sp.code {
                    last.text.push_str(&sp.text);
                    return;
                }
            }
            line.push(sp);
        };

        for tok in tokens {
            let font = if is_heading {
                font_heading
            } else if tok.bold {
                font_bold_inline
            } else {
                font_regular
            };
            let is_space_tok = tok.text.chars().all(|c| c == ' ');
            let tok_w = measure_gdip_span_width(graphics, font, format, &tok.text);

            if is_space_tok && cur_line.is_empty() {
                continue;
            }

            if cur_w + tok_w <= max_width || (cur_line.is_empty() && tok_w <= max_width) {
                push_span(&mut cur_line, tok);
                cur_w += tok_w;
            } else if !cur_line.is_empty() && tok_w <= max_width {
                result.push(MdVisualLine {
                    spans: std::mem::take(&mut cur_line),
                    is_heading,
                    height: line_h,
                });
                cur_w = 0.0;
                if !is_space_tok {
                    push_span(&mut cur_line, tok);
                    cur_w = tok_w;
                }
            } else {
                // Token quá dài (vd URL / chuỗi liền không dấu cách): ngắt theo ký tự
                if !cur_line.is_empty() {
                    result.push(MdVisualLine {
                        spans: std::mem::take(&mut cur_line),
                        is_heading,
                        height: line_h,
                    });
                    cur_w = 0.0;
                }
                let mut piece = String::new();
                let mut piece_w = 0.0;
                for ch in tok.text.chars() {
                    let mut tmp = [0u8; 4];
                    let ch_str = ch.encode_utf8(&mut tmp);
                    let cw = measure_gdip_span_width(graphics, font, format, ch_str);
                    if !piece.is_empty() && piece_w + cw > max_width {
                        push_span(
                            &mut cur_line,
                            MdSpan {
                                text: std::mem::take(&mut piece),
                                bold: tok.bold,
                                code: tok.code,
                            },
                        );
                        result.push(MdVisualLine {
                            spans: std::mem::take(&mut cur_line),
                            is_heading,
                            height: line_h,
                        });
                        piece_w = 0.0;
                    }
                    piece.push(ch);
                    piece_w += cw;
                }
                if !piece.is_empty() {
                    push_span(
                        &mut cur_line,
                        MdSpan {
                            text: piece,
                            bold: tok.bold,
                            code: tok.code,
                        },
                    );
                    cur_w = piece_w;
                }
            }
        }

        if !cur_line.is_empty() {
            result.push(MdVisualLine {
                spans: cur_line,
                is_heading,
                height: line_h,
            });
        }
    }

    if !format.is_null() {
        GdipDeleteStringFormat(format);
    }
    result
}

unsafe fn draw_markdown_line(
    graphics: *mut GpGraphics,
    line: &MdVisualLine,
    start_x: f32,
    y: f32,
    font_regular: *mut GpFont,
    font_bold_inline: *mut GpFont,
    font_heading: *mut GpFont,
) {
    if line.spans.is_empty() {
        return;
    }
    let format = create_typographic_format();
    let mut x = start_x;

    for sp in &line.spans {
        let font = if line.is_heading {
            font_heading
        } else if sp.bold {
            font_bold_inline
        } else {
            font_regular
        };
        let w = measure_gdip_span_width(graphics, font, format, &sp.text);
        let color = if line.is_heading || sp.bold {
            ARGB_TEXT_PRIMARY
        } else if sp.code {
            0xFFE4E4E7
        } else {
            0xFFD4D4D8
        };

        if sp.code && !sp.text.trim().is_empty() {
            gdiplus_draw_rounded_card(
                graphics,
                (x - 2.0).round() as i32,
                (y - 1.0).round() as i32,
                (w + 4.0).ceil() as i32,
                (line.height - 3).max(16),
                4,
                0xFF202026,
                0xFF2E2E36,
                1.0,
            );
        }

        let wide = to_wide(&sp.text);
        let rect = RectF {
            X: x,
            Y: y,
            Width: w + 8.0,
            Height: line.height as f32 + 4.0,
        };
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        GdipDrawString(
            graphics,
            wide.as_ptr(),
            wide.len() as i32 - 1,
            font,
            &rect,
            format,
            brush as *mut GpBrush,
        );
        GdipDeleteBrush(brush as *mut GpBrush);
        x += w;
    }

    if !format.is_null() {
        GdipDeleteStringFormat(format);
    }
}

fn fast_box_blur_32(pixels: &mut [u32], w: usize, h: usize, radius: usize) {
    if w == 0 || h == 0 || radius == 0 {
        return;
    }
    let mut temp = vec![0u32; pixels.len()];

    for _pass in 0..2 {
        for y in 0..h {
            let row_offset = y * w;
            for x in 0..w {
                let x_start = x.saturating_sub(radius);
                let x_end = (x + radius).min(w - 1);
                let count = (x_end - x_start + 1) as u32;

                let mut r_sum = 0u32;
                let mut g_sum = 0u32;
                let mut b_sum = 0u32;

                for ix in x_start..=x_end {
                    let px = pixels[row_offset + ix];
                    r_sum += (px >> 16) & 0xFF;
                    g_sum += (px >> 8) & 0xFF;
                    b_sum += px & 0xFF;
                }

                temp[row_offset + x] = 0xFF000000
                    | ((r_sum / count) << 16)
                    | ((g_sum / count) << 8)
                    | (b_sum / count);
            }
        }

        for x in 0..w {
            for y in 0..h {
                let y_start = y.saturating_sub(radius);
                let y_end = (y + radius).min(h - 1);
                let count = (y_end - y_start + 1) as u32;

                let mut r_sum = 0u32;
                let mut g_sum = 0u32;
                let mut b_sum = 0u32;

                for iy in y_start..=y_end {
                    let px = temp[iy * w + x];
                    r_sum += (px >> 16) & 0xFF;
                    g_sum += (px >> 8) & 0xFF;
                    b_sum += px & 0xFF;
                }

                pixels[y * w + x] = 0xFF000000
                    | ((r_sum / count) << 16)
                    | ((g_sum / count) << 8)
                    | (b_sum / count);
            }
        }
    }
}

unsafe fn apply_screen_blur(dc: windows_sys::Win32::Graphics::Gdi::HDC, w: i32, h: i32) {
    let scale_down = 4;
    let sw = (w / scale_down).max(1);
    let sh = (h / scale_down).max(1);

    let s_dc = CreateCompatibleDC(dc);
    let s_bm = CreateCompatibleBitmap(dc, sw, sh);
    let old_bm = SelectObject(s_dc, s_bm);

    SetStretchBltMode(s_dc, HALFTONE);
    StretchBlt(s_dc, 0, 0, sw, sh, dc, 0, 0, w, h, SRCCOPY);

    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = sw;
    bmi.bmiHeader.biHeight = -sh;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let pixel_count = (sw * sh) as usize;
    let mut pixels: Vec<u32> = vec![0; pixel_count];

    GetDIBits(
        s_dc,
        s_bm,
        0,
        sh as u32,
        pixels.as_mut_ptr() as *mut _,
        &mut bmi,
        DIB_RGB_COLORS,
    );

    fast_box_blur_32(&mut pixels, sw as usize, sh as usize, 3);

    SetDIBits(
        s_dc,
        s_bm,
        0,
        sh as u32,
        pixels.as_ptr() as *const _,
        &bmi,
        DIB_RGB_COLORS,
    );

    SetStretchBltMode(dc, HALFTONE);
    StretchBlt(dc, 0, 0, w, h, s_dc, 0, 0, sw, sh, SRCCOPY);

    SelectObject(s_dc, old_bm);
    DeleteObject(s_bm);
    DeleteDC(s_dc);
}

unsafe fn draw_vector_swap_icon(graphics: *mut GpGraphics, cx: i32, cy: i32, color_argb: u32) {
    // Mũi tên phải ở trên (→)
    gdiplus_draw_line(graphics, cx - 7, cy - 4, cx + 6, cy - 4, color_argb, 1.6);
    gdiplus_draw_line(graphics, cx + 3, cy - 7, cx + 6, cy - 4, color_argb, 1.6);
    gdiplus_draw_line(graphics, cx + 3, cy - 1, cx + 6, cy - 4, color_argb, 1.6);
    // Mũi tên trái ở dưới (←)
    gdiplus_draw_line(graphics, cx + 7, cy + 4, cx - 6, cy + 4, color_argb, 1.6);
    gdiplus_draw_line(graphics, cx - 3, cy + 1, cx - 6, cy + 4, color_argb, 1.6);
    gdiplus_draw_line(graphics, cx - 3, cy + 7, cx - 6, cy + 4, color_argb, 1.6);
}

#[repr(C)]
#[allow(non_snake_case)]
struct OpenFileNameW {
    lStructSize: u32,
    hwndOwner: HWND,
    hInstance: HMODULE,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: u32,
    nFilterIndex: u32,
    lpstrFile: *mut u16,
    nMaxFile: u32,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: u32,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: u32,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: *const std::ffi::c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut std::ffi::c_void,
    dwReserved: u32,
    FlagsEx: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

fn convert_txt_file_via_dialog(
    hwnd: HWND,
    opts: crate::config::ConvertOptions,
) -> Option<String> {
    let mut file_buf = vec![0u16; 4096];
    let filter: Vec<u16> = "Tệp văn bản (*.txt)\0*.txt\0Tất cả tệp (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = to_wide("Chọn file văn bản cần chuyển mã");

    let mut ofn: OpenFileNameW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OpenFileNameW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = 0x00001000 | 0x00000800 | 0x00000008; // OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let src_path = std::path::PathBuf::from(String::from_utf16_lossy(&file_buf[..end]));

    let raw_bytes = match std::fs::read(&src_path) {
        std::result::Result::Ok(b) => b,
        Err(_) => return Some("! Không thể đọc file đã chọn.".to_string()),
    };

    let input_text = match std::str::from_utf8(&raw_bytes) {
        std::result::Result::Ok(s) => s.to_string(),
        Err(_) => raw_bytes.iter().map(|&b| b as char).collect(),
    };

    let converted = hoyukey_core::convert_text(&input_text, opts);

    let stem = src_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let ext = src_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("txt");
    let out_name = format!("{}_converted.{}", stem, ext);
    let dst_path = src_path.with_file_name(&out_name);

    match std::fs::write(&dst_path, converted.as_bytes()) {
        std::result::Result::Ok(_) => Some(format!("✓ Đã lưu: {}", out_name)),
        Err(_) => Some("! Không thể ghi file kết quả.".to_string()),
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
