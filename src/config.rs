pub use hoyukey_core::config::{Charset, InputMethod, MacroEntry, TypingConfig};
pub use hoyukey_core::{CaseMode, ConvertOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchKey {
    CtrlShift,
    AltZ,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Cấu hình engine gõ tiếng Việt thuần túy (dùng chung cho mọi OS)
    pub typing: TypingConfig,
    /// Phím tắt chuyển đổi chế độ V / E
    pub switch_key: SwitchKey,
    /// Bật / Tắt phím tắt chuyển đổi (mặc định true)
    pub switch_key_enabled: bool,
    /// Tắt phím tắt tạm thời cho các ứng dụng chỉ định (mặc định false)
    pub pause_shortcut: bool,
    /// Danh sách tiến trình ứng dụng tạm dừng phím tắt chuyển đổi (mặc định "")
    pub pause_shortcut_apps: String,
    /// Sửa dấu tự do tại con trỏ (UI Automation) khi click chuột hoặc bấm phím điều hướng
    pub dynamic_caret: bool,
    /// Khởi động cùng Windows khi đăng nhập máy tính
    pub start_with_windows: bool,
    /// Tương thích trình duyệt (Chrome, Edge, Brave, Cốc Cốc...)
    pub browser_compatibility: bool,
    /// Danh sách tiến trình ứng dụng cần tương thích trình duyệt
    pub browser_apps: String,
    /// Ghi nhớ trạng thái E / V riêng cho từng ứng dụng khi chuyển cửa sổ
    pub remember_app_state: bool,
    /// Ép giới hạn RAM chạy nền
    pub limit_ram: bool,
    /// Mức RAM tối đa (MB) khi chạy nền (mốc an toàn tối thiểu 1 MB, mặc định 2 MB)
    pub max_ram_mb: u32,
    /// Thông báo khởi động (mặc định true: "HoyuKey đã kích hoạt và sẵn sàng!")
    pub notify_on_startup: bool,
    /// Thông báo chuyển ngôn ngữ (mặc định false: "Đã bật/tắt Tiếng Việt")
    pub notify_on_toggle: bool,
    /// Phát tiếng bíp ngắn khi chuyển ngôn ngữ bằng phím tắt (kiểu UniKey, mặc định false)
    pub beep_on_toggle: bool,
    /// Cập nhật cả bản thử nghiệm (pre-release) (mặc định false)
    pub update_prerelease: bool,
    /// Tự động kiểm tra cập nhật mỗi lần bật app (mặc định true)
    pub auto_check_updates: bool,
    /// Chế độ nerd: ghi log crash và hiện popup ở lần mở tiếp theo
    pub nerd_mode: bool,
    /// Công cụ chuyển mã (Toolkit): bảng mã nguồn
    pub toolkit_src_charset: Charset,
    /// Công cụ chuyển mã (Toolkit): bảng mã đích
    pub toolkit_dst_charset: Charset,
    /// Công cụ chuyển mã (Toolkit): chuyển HOA / thường / Đầu Từ
    pub toolkit_case_mode: CaseMode,
    /// Công cụ chuyển mã (Toolkit): loại bỏ dấu tiếng Việt
    pub toolkit_strip_marks: bool,
    /// Bật phím tắt nhanh Ctrl+Shift+F6 để chuyển mã Clipboard
    pub toolkit_shortcut_enabled: bool,
}

impl std::ops::Deref for Config {
    type Target = TypingConfig;
    fn deref(&self) -> &Self::Target {
        &self.typing
    }
}

impl std::ops::DerefMut for Config {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.typing
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            typing: TypingConfig::default(),
            switch_key: SwitchKey::CtrlShift,
            switch_key_enabled: true,
            pause_shortcut: false,
            pause_shortcut_apps: String::new(),
            dynamic_caret: false,
            start_with_windows: false,
            browser_compatibility: true,
            browser_apps: "chrome.exe, msedge.exe, brave.exe, coccoc.exe, opera.exe, opera_gx.exe, firefox.exe, vivaldi.exe, arc.exe, zen.exe".to_string(),
            remember_app_state: false,
            limit_ram: false,
            max_ram_mb: 1,
            notify_on_startup: true,
            notify_on_toggle: false,
            beep_on_toggle: false,
            update_prerelease: false,
            auto_check_updates: true,
            nerd_mode: false,
            toolkit_src_charset: Charset::Unicode,
            toolkit_dst_charset: Charset::Unicode,
            toolkit_case_mode: CaseMode::Keep,
            toolkit_strip_marks: false,
            toolkit_shortcut_enabled: true,
        }
    }
}

impl Config {
    pub fn toolkit_options(&self) -> ConvertOptions {
        ConvertOptions {
            src_charset: self.toolkit_src_charset,
            dst_charset: self.toolkit_dst_charset,
            case_mode: self.toolkit_case_mode,
            strip_diacritics: self.toolkit_strip_marks,
        }
    }

    /// Thư mục chứa file thực thi (.exe)
    pub fn exe_dir() -> Option<std::path::PathBuf> {
        std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()))
    }

    /// Đường dẫn config lưu tại %APPDATA%/HoyuKey/config.json (dùng cho phiên bản cũ hoặc dự phòng)
    pub fn appdata_config_path() -> Option<std::path::PathBuf> {
        let appdata = std::env::var("APPDATA").ok()?;
        let dir = std::path::PathBuf::from(appdata).join("HoyuKey");
        if !dir.exists() {
            let _ = std::fs::create_dir_all(&dir);
        }
        Some(dir.join("config.json"))
    }

    /// Đường dẫn config chính: Luôn ưu tiên lưu cùng thư mục với file thực thi (.exe)
    pub fn config_path() -> Option<std::path::PathBuf> {
        if let Some(dir) = Self::exe_dir() {
            return Some(dir.join("config.json"));
        }
        Self::appdata_config_path()
    }

    /// Nạp cấu hình với hỗ trợ tương thích ngược toàn diện giữa các phiên bản
    pub fn load() -> Self {
        let mut config = Self::default();

        let exe_cfg = Self::exe_dir().map(|d| d.join("config.json"));
        let appdata_cfg = Self::appdata_config_path();

        let mut loaded = false;

        // 1. Ưu tiên nạp từ file config.json đặt ngay cạnh file .exe
        if let Some(ref path) = exe_cfg {
            if path.exists() {
                if let Ok(content) = std::fs::read_to_string(path) {
                    config.merge_from_json(&content);
                    loaded = true;
                }
            }
        }

        // 2. Tương thích ngược: Nếu ở thư mục file .exe chưa có config.json,
        // kiểm tra nếu có config cũ từ %APPDATA%/HoyuKey/config.json thì nạp và tự động migrate sang thư mục file .exe
        if !loaded {
            if let Some(ref path) = appdata_cfg {
                if path.exists() {
                    if let Ok(content) = std::fs::read_to_string(path) {
                        config.merge_from_json(&content);
                        loaded = true;
                        // Tự động lưu sang cạnh file .exe để từ nay chạy portable độc lập
                        config.save();
                    }
                }
            }
        }

        // 3. Nếu là lần đầu khởi chạy (chưa có ở cả 2 nơi), khởi tạo file config.json ngay cạnh file .exe
        if !loaded {
            config.save();
        }

        config.start_with_windows = crate::autostart::is_autostart_enabled();
        config.load_macros();
        config
    }

    fn macros_path_from_config(cfg_path: &std::path::Path) -> std::path::PathBuf {
        cfg_path.with_file_name("macros.txt")
    }

    pub fn crash_log_path() -> Option<std::path::PathBuf> {
        Self::config_path()
            .or_else(Self::appdata_config_path)
            .map(|p| p.with_file_name("crash.log"))
    }

    fn load_macros(&mut self) {
        for opt_path in [Self::config_path(), Self::appdata_config_path()] {
            if let Some(cfg_path) = opt_path {
                let mpath = Self::macros_path_from_config(&cfg_path);
                if mpath.exists() {
                    if let Ok(content) = std::fs::read_to_string(&mpath) {
                        self.macros.clear();
                        for line in content.lines() {
                            let mut parts = line.splitn(3, '\t');
                            if let (Some(en), Some(k), Some(v)) = (parts.next(), parts.next(), parts.next()) {
                                if !k.is_empty() {
                                    self.macros.push(MacroEntry {
                                        key: k.to_string(),
                                        value: v.replace("\\n", "\n").replace("\\t", "\t"),
                                        enabled: en != "0",
                                    });
                                }
                            }
                        }
                        return;
                    }
                }
            }
        }
    }

    /// Lưu cấu hình: Ưu tiên lưu ngay cạnh file .exe, tự động dự phòng sang AppData nếu thư mục file .exe bị cấm ghi
    pub fn save(&self) {
        let mut macro_buf = String::new();
        for m in &self.macros {
            let k = m.key.replace('\t', " ").replace('\n', "");
            let v = m.value.replace('\t', "\\t").replace('\n', "\\n");
            macro_buf.push_str(if m.enabled { "1\t" } else { "0\t" });
            macro_buf.push_str(&k);
            macro_buf.push('\t');
            macro_buf.push_str(&v);
            macro_buf.push('\n');
        }

        if let Some(path) = Self::config_path() {
            let json = self.to_json_string();
            if std::fs::write(&path, &json).is_ok() {
                let _ = std::fs::write(Self::macros_path_from_config(&path), &macro_buf);
            } else if let Some(appdata_path) = Self::appdata_config_path() {
                let _ = std::fs::write(&appdata_path, json);
                let _ = std::fs::write(Self::macros_path_from_config(&appdata_path), &macro_buf);
            }
        }
    }

    pub fn to_json_string(&self) -> String {
        let escaped_browser_apps = self.browser_apps.replace('\\', "\\\\").replace('"', "\\\"");
        let escaped_pause_apps = self.pause_shortcut_apps.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "{{\n  \"enabled\": {},\n  \"input_method\": \"{}\",\n  \"charset\": \"{}\",\n  \"modern_tone\": {},\n  \"switch_key\": \"{}\",\n  \"switch_key_enabled\": {},\n  \"pause_shortcut\": {},\n  \"pause_shortcut_apps\": \"{}\",\n  \"auto_restore\": {},\n  \"free_marking\": {},\n  \"smart_english\": {},\n  \"modify_tone_in_word\": {},\n  \"simple_telex\": {},\n  \"dynamic_caret\": {},\n  \"start_with_windows\": {},\n  \"auto_caps_line\": {},\n  \"auto_caps_sentence\": {},\n  \"auto_period_enter\": {},\n  \"macro_enabled\": {},\n  \"browser_compatibility\": {},\n  \"browser_apps\": \"{}\",\n  \"remember_app_state\": {},\n  \"limit_ram\": {},\n  \"max_ram_mb\": {},\n  \"notify_on_startup\": {},\n  \"notify_on_toggle\": {},\n  \"beep_on_toggle\": {},\n  \"update_prerelease\": {},\n  \"auto_check_updates\": {},\n  \"nerd_mode\": {},\n  \"toolkit_src_charset\": \"{}\",\n  \"toolkit_dst_charset\": \"{}\",\n  \"toolkit_case_mode\": \"{}\",\n  \"toolkit_strip_marks\": {},\n  \"toolkit_shortcut_enabled\": {}\n}}\n",
            self.enabled,
            match self.input_method {
                InputMethod::Telex => "Telex",
                InputMethod::Vni => "VNI",
            },
            match self.charset {
                Charset::Unicode => "Unicode",
                Charset::Tcvn3 => "TCVN3",
                Charset::VniWindows => "VNI",
            },
            self.modern_tone,
            match self.switch_key {
                SwitchKey::CtrlShift => "CtrlShift",
                SwitchKey::AltZ => "AltZ",
            },
            self.switch_key_enabled,
            self.pause_shortcut,
            escaped_pause_apps,
            self.auto_restore,
            self.free_marking,
            self.smart_english,
            self.modify_tone_in_word,
            self.simple_telex,
            self.dynamic_caret,
            self.start_with_windows,
            self.auto_caps_line,
            self.auto_caps_sentence,
            self.auto_period_enter,
            self.macro_enabled,
            self.browser_compatibility,
            escaped_browser_apps,
            self.remember_app_state,
            self.limit_ram,
            self.max_ram_mb,
            self.notify_on_startup,
            self.notify_on_toggle,
            self.beep_on_toggle,
            self.update_prerelease,
            self.auto_check_updates,
            self.nerd_mode,
            charset_to_str(self.toolkit_src_charset),
            charset_to_str(self.toolkit_dst_charset),
            match self.toolkit_case_mode {
                CaseMode::Keep => "Keep",
                CaseMode::Upper => "Upper",
                CaseMode::Lower => "Lower",
                CaseMode::Title => "Title",
            },
            self.toolkit_strip_marks,
            self.toolkit_shortcut_enabled,
        )
    }

    /// Trích xuất và cập nhật cấu hình từ JSON mà không phụ thuộc vào thứ tự hay định dạng (hỗ trợ nhiều dòng, 1 dòng minified, thiếu trường hoặc thừa trường)
    pub fn merge_from_json(&mut self, json: &str) {
        for (key, val) in parse_json_key_values(json) {
            match key.as_str() {
                "enabled" => self.enabled = val == "true",
                "input_method" => {
                    if val.eq_ignore_ascii_case("vni") {
                        self.input_method = InputMethod::Vni;
                    } else {
                        self.input_method = InputMethod::Telex;
                    }
                }
                "charset" => {
                    if val.eq_ignore_ascii_case("tcvn3") || val.eq_ignore_ascii_case("abc") {
                        self.charset = Charset::Tcvn3;
                    } else if val.eq_ignore_ascii_case("vni") || val.eq_ignore_ascii_case("vni-windows") {
                        self.charset = Charset::VniWindows;
                    } else {
                        self.charset = Charset::Unicode;
                    }
                }
                "modern_tone" => self.modern_tone = val == "true",
                "switch_key" => {
                    if val.eq_ignore_ascii_case("altz") {
                        self.switch_key = SwitchKey::AltZ;
                    } else {
                        self.switch_key = SwitchKey::CtrlShift;
                    }
                }
                "switch_key_enabled" => self.switch_key_enabled = val == "true",
                "pause_shortcut" => self.pause_shortcut = val == "true",
                "pause_shortcut_apps" => self.pause_shortcut_apps = val,
                "auto_restore" => self.auto_restore = val == "true",
                "free_marking" => self.free_marking = val == "true",
                "smart_english" => self.smart_english = val == "true",
                "modify_tone_in_word" => self.modify_tone_in_word = val == "true",
                "simple_telex" => self.simple_telex = val == "true",
                "dynamic_caret" => self.dynamic_caret = val == "true",
                "auto_caps_line" => self.auto_caps_line = val == "true",
                "auto_caps_sentence" => self.auto_caps_sentence = val == "true",
                "auto_period_enter" => self.auto_period_enter = val == "true",
                "macro_enabled" => self.macro_enabled = val == "true",
                "browser_compatibility" => self.browser_compatibility = val == "true",
                "browser_apps" => self.browser_apps = val,
                "remember_app_state" => self.remember_app_state = val == "true",
                "limit_ram" => self.limit_ram = val == "true",
                "max_ram_mb" => {
                    if let Ok(v) = val.parse::<u32>() {
                        self.max_ram_mb = v.clamp(0, 16);
                    }
                }
                "notify_on_startup" => self.notify_on_startup = val == "true",
                "notify_on_toggle" => self.notify_on_toggle = val == "true",
                "beep_on_toggle" => self.beep_on_toggle = val == "true",
                "update_prerelease" => self.update_prerelease = val == "true",
                "auto_check_updates" => self.auto_check_updates = val == "true",
                "nerd_mode" => self.nerd_mode = val == "true",
                "toolkit_src_charset" => self.toolkit_src_charset = parse_charset(&val),
                "toolkit_dst_charset" => self.toolkit_dst_charset = parse_charset(&val),
                "toolkit_case_mode" => {
                    self.toolkit_case_mode = if val.eq_ignore_ascii_case("upper") {
                        CaseMode::Upper
                    } else if val.eq_ignore_ascii_case("lower") {
                        CaseMode::Lower
                    } else if val.eq_ignore_ascii_case("title") {
                        CaseMode::Title
                    } else {
                        CaseMode::Keep
                    };
                }
                "toolkit_strip_marks" => self.toolkit_strip_marks = val == "true",
                "toolkit_shortcut_enabled" => self.toolkit_shortcut_enabled = val == "true",
                // Tương thích ngược: Bỏ qua các trường lạ/chưa hỗ trợ mà không làm hỏng cấu hình
                _ => {}
            }
        }
    }
}

fn charset_to_str(c: Charset) -> &'static str {
    match c {
        Charset::Unicode => "Unicode",
        Charset::Tcvn3 => "TCVN3",
        Charset::VniWindows => "VNI",
    }
}

fn parse_charset(val: &str) -> Charset {
    if val.eq_ignore_ascii_case("tcvn3") || val.eq_ignore_ascii_case("abc") {
        Charset::Tcvn3
    } else if val.eq_ignore_ascii_case("vni") || val.eq_ignore_ascii_case("vni-windows") {
        Charset::VniWindows
    } else {
        Charset::Unicode
    }
}

/// Tokenizer JSON siêu nhẹ độc lập (zero-dependency), chịu lỗi cao, hỗ trợ cả JSON đa dòng lẫn 1 dòng
fn parse_json_key_values(json: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let chars: Vec<char> = json.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        if chars[i] == '"' {
            i += 1;
            let mut key = String::new();
            while i < n && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < n {
                    key.push(chars[i + 1]);
                    i += 2;
                } else {
                    key.push(chars[i]);
                    i += 1;
                }
            }
            if i < n && chars[i] == '"' {
                i += 1;
            }

            while i < n && (chars[i].is_whitespace() || chars[i] == ':') {
                i += 1;
            }

            if i >= n {
                break;
            }

            let mut val = String::new();
            if chars[i] == '"' {
                i += 1;
                while i < n && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < n {
                        val.push(chars[i + 1]);
                        i += 2;
                    } else {
                        val.push(chars[i]);
                        i += 1;
                    }
                }
                if i < n && chars[i] == '"' {
                    i += 1;
                }
            } else {
                while i < n && chars[i] != ',' && chars[i] != '}' && !chars[i].is_whitespace() {
                    val.push(chars[i]);
                    i += 1;
                }
            }

            results.push((key, val));
        } else {
            i += 1;
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backward_compatibility_old_version() {
        // Giả lập file config của bản cũ (thiếu browser_compatibility, browser_apps, auto_caps...)
        let old_json = r#"{
            "enabled": false,
            "input_method": "VNI",
            "modern_tone": false,
            "switch_key": "AltZ",
            "auto_restore": false
        }"#;

        let mut config = Config::default();
        config.merge_from_json(old_json);

        // Các trường cũ phải được nạp chính xác
        assert_eq!(config.enabled, false);
        assert_eq!(config.input_method, InputMethod::Vni);
        assert_eq!(config.modern_tone, false);
        assert_eq!(config.switch_key, SwitchKey::AltZ);
        assert_eq!(config.auto_restore, false);

        // Các trường mới chưa có trong bản cũ phải tự động giữ giá trị default tối ưu của bản mới
        assert_eq!(config.browser_compatibility, true);
        assert!(config.browser_apps.contains("chrome.exe"));
        assert_eq!(config.smart_english, true);
        assert_eq!(config.remember_app_state, false);
        assert_eq!(config.limit_ram, false);
        assert_eq!(config.max_ram_mb, 1);
        assert_eq!(config.notify_on_startup, true);
        assert_eq!(config.notify_on_toggle, false);
        assert_eq!(config.update_prerelease, false);
        assert_eq!(config.auto_check_updates, true);
    }

    #[test]
    fn test_ram_limit_config() {
        let json_with_ram = r#"{"limit_ram": true, "max_ram_mb": 4}"#;
        let mut config = Config::default();
        config.merge_from_json(json_with_ram);
        assert_eq!(config.limit_ram, true);
        assert_eq!(config.max_ram_mb, 4);

        // Kiểm tra mốc 0 (512 KB)
        let json_512k = r#"{"limit_ram": true, "max_ram_mb": 0}"#;
        let mut config2 = Config::default();
        config2.merge_from_json(json_512k);
        assert_eq!(config2.max_ram_mb, 0);
    }

    #[test]
    fn test_remember_app_state_parsing() {
        let json_with_remember = r#"{"remember_app_state": true}"#;
        let mut config = Config::default();
        config.merge_from_json(json_with_remember);
        assert_eq!(config.remember_app_state, true);

        let serialized = config.to_json_string();
        assert!(serialized.contains("\"remember_app_state\": true"));
    }

    #[test]
    fn test_forward_compatibility_future_fields() {
        // Giả lập file config có chứa trường mới trong tương lai
        let future_json = r#"{
            "enabled": true,
            "future_ai_feature": true,
            "unknown_new_setting": "awesome",
            "browser_apps": "custom_browser.exe"
        }"#;

        let mut config = Config::default();
        config.merge_from_json(future_json);

        assert_eq!(config.enabled, true);
        assert_eq!(config.browser_apps, "custom_browser.exe");
    }

    #[test]
    fn test_minified_one_line_json() {
        let minified = r#"{"enabled":false,"input_method":"VNI","browser_compatibility":false}"#;
        let mut config = Config::default();
        config.merge_from_json(minified);

        assert_eq!(config.enabled, false);
        assert_eq!(config.input_method, InputMethod::Vni);
        assert_eq!(config.browser_compatibility, false);
    }
}
