use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamLibraryEntry {
    pub path: String,
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamAppManifest {
    pub appid: String,
    pub name: String,
    pub installdir: String,
    pub size_on_disk: Option<u64>,
    pub state_flags: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum VdfValue {
    Str(String),
    Obj(BTreeMap<String, VdfValue>),
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn parse(mut self) -> Result<BTreeMap<String, VdfValue>, String> {
        let mut root = BTreeMap::new();
        self.skip_ws_and_comments();
        while !self.eof() {
            let Some(key) = self.parse_string()? else {
                break;
            };
            self.skip_ws_and_comments();
            let value = self.parse_value()?;
            root.insert(key.to_ascii_lowercase(), value);
            self.skip_ws_and_comments();
        }
        Ok(root)
    }

    fn eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            while let Some(b) = self.peek() {
                if b.is_ascii_whitespace() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if self.peek() == Some(b'/') && self.bytes.get(self.pos + 1) == Some(&b'/') {
                while let Some(b) = self.bump() {
                    if b == b'\n' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn parse_value(&mut self) -> Result<VdfValue, String> {
        self.skip_ws_and_comments();
        match self.peek() {
            Some(b'{') => {
                self.pos += 1;
                let mut obj = BTreeMap::new();
                loop {
                    self.skip_ws_and_comments();
                    match self.peek() {
                        Some(b'}') => {
                            self.pos += 1;
                            break;
                        }
                        Some(_) => {
                            let Some(key) = self.parse_string()? else {
                                return Err("expected key or '}'".to_string());
                            };
                            self.skip_ws_and_comments();
                            let val = self.parse_value()?;
                            obj.insert(key.to_ascii_lowercase(), val);
                        }
                        None => return Err("unterminated object".to_string()),
                    }
                }
                Ok(VdfValue::Obj(obj))
            }
            Some(b'"') => Ok(VdfValue::Str(self.parse_quoted_string()?)),
            Some(_) => Err(format!("unexpected token at {}", self.pos)),
            None => Err("unexpected end of input".to_string()),
        }
    }

    fn parse_string(&mut self) -> Result<Option<String>, String> {
        self.skip_ws_and_comments();
        match self.peek() {
            Some(b'"') => Ok(Some(self.parse_quoted_string()?)),
            Some(b'}') | None => Ok(None),
            Some(_) => Err(format!("expected quoted string at {}", self.pos)),
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, String> {
        if self.bump() != Some(b'"') {
            return Err("expected '\"'".to_string());
        }
        let mut out = String::new();
        while let Some(b) = self.bump() {
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(next) = self.bump() else {
                        return Err("unterminated escape".to_string());
                    };
                    match next {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        other => {
                            out.push('\\');
                            out.push(other as char);
                        }
                    }
                }
                other => out.push(other as char),
            }
        }
        Err("unterminated string".to_string())
    }
}

fn as_obj(value: &VdfValue) -> Option<&BTreeMap<String, VdfValue>> {
    match value {
        VdfValue::Obj(map) => Some(map),
        _ => None,
    }
}

fn as_str(value: &VdfValue) -> Option<&str> {
    match value {
        VdfValue::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn get<'a>(obj: &'a BTreeMap<String, VdfValue>, key: &str) -> Option<&'a VdfValue> {
    obj.get(&key.to_ascii_lowercase())
}

pub fn parse_library_folders(content: &str) -> Vec<SteamLibraryEntry> {
    let Ok(root) = Parser::new(content).parse() else {
        return Vec::new();
    };
    let Some(libraryfolders) = get(&root, "libraryfolders").and_then(as_obj) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    for (key, value) in libraryfolders {
        match value {
            VdfValue::Obj(obj) => {
                // Modern format: "0" { "path" "..." "apps" { "123" "456" } }
                let path = get(obj, "path")
                    .and_then(as_str)
                    .unwrap_or_default()
                    .trim();
                if path.is_empty() {
                    continue;
                }
                let mut apps = Vec::new();
                if let Some(apps_obj) = get(obj, "apps").and_then(as_obj) {
                    for app_id in apps_obj.keys() {
                        if !app_id.trim().is_empty() {
                            apps.push(app_id.clone());
                        }
                    }
                }
                apps.sort();
                apps.dedup();
                entries.push(SteamLibraryEntry {
                    path: path.to_string(),
                    apps,
                });
            }
            VdfValue::Str(path) => {
                // Legacy format: "1" "D:\\SteamLibrary"
                let path = path.trim();
                if path.is_empty() {
                    continue;
                }
                // Skip non-path metadata entries like TimeNextStatsReport/ContentStatsID.
                let key_is_numeric = key.trim().chars().all(|c| c.is_ascii_digit());
                let looks_like_path =
                    path.contains('\\') || path.contains('/') || path.contains(':');
                if key_is_numeric || looks_like_path {
                    entries.push(SteamLibraryEntry {
                        path: path.to_string(),
                        apps: Vec::new(),
                    });
                }
            }
        }
    }
    entries
}

pub fn parse_app_manifest(content: &str) -> Option<SteamAppManifest> {
    let root = Parser::new(content).parse().ok()?;
    let app_state = get(&root, "AppState").and_then(as_obj)?;
    let appid = get(app_state, "appid").and_then(as_str)?.trim().to_string();
    let name = get(app_state, "name").and_then(as_str)?.trim().to_string();
    let installdir = get(app_state, "installdir")
        .and_then(as_str)?
        .trim()
        .to_string();
    if appid.is_empty() || installdir.is_empty() {
        return None;
    }
    let size_on_disk = get(app_state, "SizeOnDisk")
        .and_then(as_str)
        .and_then(|s| s.parse::<u64>().ok());
    let state_flags = get(app_state, "StateFlags")
        .and_then(as_str)
        .and_then(|s| s.parse::<u32>().ok());
    Some(SteamAppManifest {
        appid,
        name: if name.is_empty() {
            installdir.clone()
        } else {
            name
        },
        installdir,
        size_on_disk,
        state_flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modern_libraryfolders_with_windows_escaped_paths() {
        let content = r#"
"libraryfolders"
{
    "0"
    {
        "path"      "C:\\Program Files (x86)\\Steam"
        "label"     ""
        "contentid" "123"
        "totalsize" "0"
        "apps"
        {
            "730"       "12345"
            "570"       "99999"
        }
    }
    "1"
    {
        "path"      "D:\\SteamLibrary"
        "apps"
        {
            "440"       "111"
        }
    }
}
"#;
        let entries = parse_library_folders(content);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, r"C:\Program Files (x86)\Steam");
        assert_eq!(entries[0].apps, vec!["570".to_string(), "730".to_string()]);
        assert_eq!(entries[1].path, r"D:\SteamLibrary");
        assert_eq!(entries[1].apps, vec!["440".to_string()]);
    }

    #[test]
    fn parses_legacy_libraryfolders() {
        let content = r#"
"LibraryFolders"
{
    "TimeNextStatsReport" "1234567890"
    "1" "D:\\SteamLibrary"
    "2" "E:\\Games\\Steam"
}
"#;
        let entries = parse_library_folders(content);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, r"D:\SteamLibrary");
        assert!(entries[0].apps.is_empty());
        assert_eq!(entries[1].path, r"E:\Games\Steam");
    }

    #[test]
    fn parses_linux_steamos_paths() {
        let content = r#"
"libraryfolders"
{
    "0"
    {
        "path"      "/home/deck/.local/share/Steam"
        "apps"
        {
            "1245620"   "0"
        }
    }
    "1"
    {
        "path"      "/run/media/mmcblk0p1/SteamLibrary"
        "apps"
        {
            "220"       "0"
        }
    }
}
"#;
        let entries = parse_library_folders(content);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "/home/deck/.local/share/Steam");
        assert_eq!(entries[0].apps, vec!["1245620".to_string()]);
        assert_eq!(entries[1].path, "/run/media/mmcblk0p1/SteamLibrary");
    }

    #[test]
    fn parses_appmanifest_acf() {
        let content = r#"
"AppState"
{
    "appid"     "413150"
    "Universe"      "1"
    "name"      "Stardew Valley"
    "StateFlags"        "4"
    "installdir"        "Stardew Valley"
    "SizeOnDisk"        "685323264"
}
"#;
        let manifest = parse_app_manifest(content).expect("manifest should parse");
        assert_eq!(manifest.appid, "413150");
        assert_eq!(manifest.name, "Stardew Valley");
        assert_eq!(manifest.installdir, "Stardew Valley");
        assert_eq!(manifest.size_on_disk, Some(685_323_264));
        assert_eq!(manifest.state_flags, Some(4));
    }

    #[test]
    fn parses_appmanifest_with_comments_and_escapes() {
        let content = r#"
"AppState"
{
    // this is a comment
    "appid"     "250900"
    "name"      "The Binding of Isaac: Rebirth"
    "installdir"        "The Binding of Isaac Rebirth"
    "StateFlags"        "4"
}
"#;
        let manifest = parse_app_manifest(content).expect("manifest should parse");
        assert_eq!(manifest.appid, "250900");
        assert_eq!(manifest.name, "The Binding of Isaac: Rebirth");
        assert_eq!(manifest.installdir, "The Binding of Isaac Rebirth");
        assert_eq!(manifest.size_on_disk, None);
    }

    #[test]
    fn returns_none_for_invalid_manifest() {
        assert!(parse_app_manifest("not a vdf").is_none());
        assert!(parse_app_manifest(r#""AppState" { "name" "X" }"#).is_none());
    }
}
