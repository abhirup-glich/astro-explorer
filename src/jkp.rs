use crate::config::BirthProfile;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ASTRO_JKP_MAGIC: &[u8] = b"ASTROEXP_JKP_V1\n";

#[derive(Debug, Clone)]
pub struct JkpImportReport {
    pub format_detected: String,
    pub tables_found: Vec<String>,
    pub profiles: Vec<BirthProfile>,
    pub notes: String,
}

/// Opens a native OS file explorer dialog (Windows PowerShell, macOS osascript, Linux zenity/kdialog).
pub fn pick_open_file(title: &str, patterns: &[(&str, &str)]) -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        let _ = (title, patterns);
        return None;
    }
    #[cfg(target_os = "windows")]
    {
        let mut filters = Vec::new();
        for (label, glob) in patterns {
            let win_glob = glob.split_whitespace().collect::<Vec<_>>().join(";");
            filters.push(format!("{label} ({win_glob})|{win_glob}"));
        }
        filters.push("All files (*.*)|*.*".into());
        let filter_str = filters.join("|").replace('\'', "''");
        let safe_title = title.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.OpenFileDialog; \
             $d.Title = '{safe_title}'; \
             $d.Filter = '{filter_str}'; \
             if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.FileName }}"
        );
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        let _ = patterns;
        let safe_title = title.replace('"', "\\\"");
        let script = format!("POSIX path of (choose file with prompt \"{safe_title}\")");
        if let Ok(out) = Command::new("osascript").args(["-e", &script]).output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        return None;
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        if let Ok(mut cmd) = zenity_cmd() {
            cmd.arg("--file-selection").arg("--title").arg(title);
            for (label, glob) in patterns {
                cmd.arg(format!("--file-filter={label} | {glob}"));
            }
            cmd.arg("--file-filter=All files | *");
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !s.is_empty() {
                        return Some(PathBuf::from(s));
                    }
                }
                return None;
            }
        }
        if let Ok(out) = Command::new("kdialog").arg("--getopenfilename").arg(".").output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        None
    }
}

/// Opens a native OS Save dialog (Windows PowerShell, macOS osascript, Linux zenity/kdialog).
pub fn pick_save_file(title: &str, default_path: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        let _ = title;
        return Some(default_path.to_path_buf());
    }
    #[cfg(target_os = "windows")]
    {
        let safe_title = title.replace('\'', "''");
        let def_name = default_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("report.pdf")
            .replace('\'', "''");
        let def_dir = default_path
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default()
            .replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.SaveFileDialog; \
             $d.Title = '{safe_title}'; \
             $d.FileName = '{def_name}'; \
             if ('{def_dir}' -ne '') {{ $d.InitialDirectory = '{def_dir}' }}; \
             if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.FileName }}"
        );
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        let safe_title = title.replace('"', "\\\"");
        let def_name = default_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("report.pdf")
            .replace('"', "\\\"");
        let script = format!(
            "POSIX path of (choose file name with prompt \"{safe_title}\" default name \"{def_name}\")"
        );
        if let Ok(out) = Command::new("osascript").args(["-e", &script]).output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        return None;
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        if let Ok(mut cmd) = zenity_cmd() {
            cmd.arg("--file-selection")
                .arg("--save")
                .arg("--confirm-overwrite")
                .arg("--title")
                .arg(title)
                .arg(format!("--filename={}", default_path.display()));
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !s.is_empty() {
                        return Some(PathBuf::from(s));
                    }
                }
                return None;
            }
        }
        if let Ok(out) = Command::new("kdialog")
            .arg("--getsavefilename")
            .arg(default_path)
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
        None
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
fn zenity_cmd() -> Result<Command, ()> {
    if Path::new("/usr/bin/zenity").exists() {
        Ok(Command::new("/usr/bin/zenity"))
    } else {
        Ok(Command::new("zenity"))
    }
}

/// Saves a list of profiles as an Astro Explorer offline `.jkp` database file.
pub fn save_jkp_db(path: &Path, profiles: &[BirthProfile]) -> Result<PathBuf, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    let mut bytes = Vec::with_capacity(ASTRO_JKP_MAGIC.len() + json.len());
    bytes.extend_from_slice(ASTRO_JKP_MAGIC);
    bytes.extend_from_slice(json.as_bytes());
    fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(path.to_path_buf())
}

/// Loads Astro Explorer `.jkp`, legacy MS Jet 3.5/4.0 `.JKD`/`.JKP`/`.MDB`/`.DAT`, or `.json`.
pub fn load_jkp_or_db(path: &Path) -> Result<JkpImportReport, String> {
    let data = fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;

    // 1. Astro Explorer native .jkp
    if data.starts_with(ASTRO_JKP_MAGIC) {
        let body = &data[ASTRO_JKP_MAGIC.len()..];
        let profiles: Vec<BirthProfile> =
            serde_json::from_slice(body).map_err(|e| format!("Invalid Astro Explorer .jkp JSON: {e}"))?;
        return Ok(JkpImportReport {
            format_detected: "Astro Explorer .jkp Database".into(),
            tables_found: vec!["Profiles".into()],
            notes: format!("Loaded {} profile(s) from native .jkp file.", profiles.len()),
            profiles,
        });
    }

    // 2. Legacy MS Jet / Access DB (`.JKD`, `.JKP`, `.MDB`, `.DAT`)
    if data.len() >= 24 && &data[4..19] == b"Standard Jet DB" {
        let jet_ver = data[0x14];
        let fmt_label = if jet_ver == 0 {
            "MS Jet 3.5 (Access 97) .JKD/.JKP/.MDB"
        } else {
            "MS Jet 4.0 (Access 2000+) .JKD/.JKP/.MDB"
        };

        // Pure-Rust Jet 3.5 Person table reader (zero external tools, 100% offline!)
        if jet_ver == 0 {
            let report = parse_jet3_person_table(&data, fmt_label);
            if !report.profiles.is_empty() {
                return Ok(report);
            }
        }

        // Optional fallback to mdb-export if installed for Jet 4 or non-standard layouts
        if let Some(report) = try_mdbtools_import(path, fmt_label) {
            return Ok(report);
        }

        return Ok(scan_jet_offline(&data, fmt_label));
    }

    // 3. Plain JSON (array of profiles or single profile)
    if let Ok(list) = serde_json::from_slice::<Vec<BirthProfile>>(&data) {
        return Ok(JkpImportReport {
            format_detected: "JSON Profile Database".into(),
            tables_found: vec!["Profiles".into()],
            notes: format!("Loaded {} profile(s) from JSON array.", list.len()),
            profiles: list,
        });
    }
    if let Ok(single) = serde_json::from_slice::<BirthProfile>(&data) {
        return Ok(JkpImportReport {
            format_detected: "JSON Single Profile".into(),
            tables_found: vec!["Profile".into()],
            notes: "Loaded 1 profile from JSON file.".into(),
            profiles: vec![single],
        });
    }

    Err("Unrecognized database format. Supported: .JKD, .JKP, .MDB, .DAT (MS Jet) and .json.".into())
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// Pure-Rust MS Jet 3.5 reader for Horoscope Explorer's `Person` table (2048-byte pages,
/// all-text variable-length columns as found in `dbnew.JKD`).
fn parse_jet3_person_table(data: &[u8], fmt_label: &str) -> JkpImportReport {
    const PAGE_SIZE: usize = 2048;
    let num_pages = data.len() / PAGE_SIZE;

    let mut target_tdef: Option<usize> = None;
    let mut col_names: Vec<String> = Vec::new();
    let mut expected_rows = 0u32;

    for p in 0..num_pages {
        let pg = &data[p * PAGE_SIZE..(p + 1) * PAGE_SIZE];
        if pg[0] != 2 || pg[1] != 1 {
            continue;
        }
        let nrows = read_u32_le(pg, 0x0c);
        let nvar = read_u16_le(pg, 0x17) as usize;
        let ncols = read_u16_le(pg, 0x19) as usize;
        let nridx = read_u32_le(pg, 0x1f) as usize;
        if ncols == 0 || ncols > 64 || nvar != ncols {
            continue;
        }
        let mut pos = 0x2b + 8 * nridx + 18 * ncols;
        if pos >= PAGE_SIZE {
            continue;
        }
        let mut names = Vec::with_capacity(ncols);
        let mut ok = true;
        for _ in 0..ncols {
            if pos >= PAGE_SIZE {
                ok = false;
                break;
            }
            let nlen = pg[pos] as usize;
            pos += 1;
            if pos + nlen > PAGE_SIZE {
                ok = false;
                break;
            }
            let s = String::from_utf8_lossy(&pg[pos..pos + nlen]).to_string();
            pos += nlen;
            names.push(s);
        }
        if !ok {
            continue;
        }
        let lower: Vec<String> = names.iter().map(|s| s.to_lowercase()).collect();
        if lower.iter().any(|n| n == "name")
            && lower.iter().any(|n| n == "year")
            && lower.iter().any(|n| n == "latdeg" || n == "city")
        {
            target_tdef = Some(p);
            col_names = lower;
            expected_rows = nrows;
            break;
        }
    }

    let Some(tdef_page) = target_tdef else {
        return scan_jet_offline(data, fmt_label);
    };

    let ncols = col_names.len();
    let null_bytes = (ncols + 7) / 8;
    let col_idx = |keys: &[&str]| -> Option<usize> {
        col_names.iter().position(|n| keys.iter().any(|k| n == k))
    };
    let i_name = col_idx(&["name"]);
    let i_sex = col_idx(&["sex", "gender"]);
    let i_day = col_idx(&["day"]);
    let i_month = col_idx(&["month"]);
    let i_year = col_idx(&["year"]);
    let i_hour = col_idx(&["hour"]);
    let i_min = col_idx(&["minutes", "minute", "min"]);
    let i_sec = col_idx(&["seconds", "second", "sec"]);
    let i_ampm = col_idx(&["ampm", "am_pm"]);
    let i_country = col_idx(&["country"]);
    let i_latd = col_idx(&["latdeg", "lat"]);
    let i_latm = col_idx(&["latmt", "latmin"]);
    let i_ns = col_idx(&["textns", "noso", "ns"]);
    let i_lond = col_idx(&["longdeg", "londeg", "lon"]);
    let i_lonm = col_idx(&["longmt", "lonmin"]);
    let i_ew = col_idx(&["textew", "eawe", "ew"]);
    let i_city = col_idx(&["city", "place"]);
    let i_gmt = col_idx(&["gmtdiff", "gmtdif", "tz"]);

    let mut profiles = Vec::new();
    for p in 0..num_pages {
        let pg = &data[p * PAGE_SIZE..(p + 1) * PAGE_SIZE];
        if pg[0] != 1 || read_u32_le(pg, 4) != tdef_page as u32 {
            continue;
        }
        let nrecs = read_u16_le(pg, 8) as usize;
        for r in 0..nrecs {
            let off_pos = 0x0a + r * 2;
            if off_pos + 2 > PAGE_SIZE {
                break;
            }
            let roff = read_u16_le(pg, off_pos);
            if (roff & 0x4000) != 0 || (roff & 0x8000) != 0 {
                continue;
            }
            let start = (roff & 0x1fff) as usize;
            let end = if r == 0 {
                PAGE_SIZE
            } else {
                (read_u16_le(pg, off_pos - 2) & 0x1fff) as usize
            };
            if start >= end || end > PAGE_SIZE {
                continue;
            }
            let row = &pg[start..end];
            if row.len() < null_bytes + 4 || row[0] as usize != ncols {
                continue;
            }
            let off_end = row.len() - null_bytes - 1;
            let var_cnt = row[off_end] as usize;
            if var_cnt != ncols || off_end < var_cnt + 2 {
                continue;
            }
            let off_start = off_end - (var_cnt + 1);
            let mut offsets = Vec::with_capacity(var_cnt + 1);
            for k in 0..=var_cnt {
                offsets.push(row[off_end - 1 - k] as usize);
            }
            if offsets.windows(2).any(|w| w[0] > w[1] || w[1] > off_start) {
                continue;
            }
            let vals: Vec<String> = (0..var_cnt)
                .map(|k| {
                    row[offsets[k]..offsets[k + 1]]
                        .iter()
                        .map(|&b| b as char)
                        .collect::<String>()
                        .trim()
                        .to_string()
                })
                .collect();

            let get = |idx: Option<usize>| idx.and_then(|i| vals.get(i)).map(|s| s.as_str()).unwrap_or("");
            let name = get(i_name);
            if name.is_empty() {
                continue;
            }
            let year: i32 = get(i_year).parse().unwrap_or(1995);
            let month: u32 = get(i_month).parse::<u32>().unwrap_or(1).clamp(1, 12);
            let day: u32 = get(i_day).parse::<u32>().unwrap_or(1).clamp(1, 31);
            let mut hour: u32 = get(i_hour).parse::<u32>().unwrap_or(12).clamp(0, 23);
            let ampm = get(i_ampm).to_uppercase();
            if (ampm == "2" || ampm == "PM") && hour < 12 {
                hour += 12;
            } else if (ampm == "1" || ampm == "AM") && hour == 12 {
                hour = 0;
            }
            let minute: u32 = get(i_min).parse::<u32>().unwrap_or(0).clamp(0, 59);
            let second: u32 = get(i_sec).parse::<u32>().unwrap_or(0).clamp(0, 59);
            let lat_d: f64 = get(i_latd).parse().unwrap_or(28.0);
            let lat_m: f64 = get(i_latm).parse().unwrap_or(0.0);
            let mut lat = lat_d + lat_m / 60.0;
            if get(i_ns).to_uppercase().starts_with('S') {
                lat = -lat.abs();
            }
            let lon_d: f64 = get(i_lond).parse().unwrap_or(77.0);
            let lon_m: f64 = get(i_lonm).parse().unwrap_or(0.0);
            let mut lon = lon_d + lon_m / 60.0;
            if get(i_ew).to_uppercase().starts_with('W') {
                lon = -lon.abs();
            }
            let tz = parse_tz(get(i_gmt));
            let sex = get(i_sex);
            let gender = if sex == "2" || sex.eq_ignore_ascii_case("f") || sex.eq_ignore_ascii_case("female") {
                "Female"
            } else {
                "Male"
            };
            let city = get(i_city);
            let country = get(i_country);
            profiles.push(BirthProfile {
                name: name.to_string(),
                gender: gender.into(),
                year,
                month,
                day,
                hour,
                minute,
                second,
                place: if city.is_empty() { "New Delhi".into() } else { city.into() },
                country: if country.is_empty() { "India".into() } else { country.into() },
                latitude: lat,
                longitude: lon,
                tz_offset_hours: tz,
                notes: "Imported from MS Jet 3.5 Person table".into(),
            });
        }
    }

    JkpImportReport {
        format_detected: format!("{fmt_label} (Pure-Rust Reader)"),
        tables_found: col_names,
        notes: format!(
            "Decoded {} / {} Person records offline directly from Jet 3.5 pages!",
            profiles.len(),
            expected_rows
        ),
        profiles,
    }
}

fn try_mdbtools_import(path: &Path, fmt_label: &str) -> Option<JkpImportReport> {
    let tables_out = Command::new("mdb-tables").arg("-1").arg(path).output().ok()?;
    if !tables_out.status.success() {
        return None;
    }
    let tables: Vec<String> = String::from_utf8_lossy(&tables_out.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut profiles = Vec::new();
    for tbl in &tables {
        let exp = Command::new("mdb-export").arg(path).arg(tbl).output().ok()?;
        if !exp.status.success() {
            continue;
        }
        let csv = String::from_utf8_lossy(&exp.stdout);
        let mut lines = csv.lines();
        let Some(header_line) = lines.next() else { continue };
        let headers: Vec<String> = split_csv_line(header_line)
            .into_iter()
            .map(|h| h.to_lowercase())
            .collect();
        let col = |names: &[&str]| -> Option<usize> {
            headers.iter().position(|h| names.iter().any(|n| h == n))
        };
        let Some(i_name) = col(&["name", "personname", "pername"]) else { continue };
        let i_day = col(&["day", "bday"]);
        let i_month = col(&["month", "bmonth"]);
        let i_year = col(&["year", "byear"]);
        let i_hour = col(&["hour", "bhour"]);
        let i_min = col(&["minutes", "minute", "min", "bmin"]);
        let i_ampm = col(&["ampm", "am_pm"]);
        let i_sex = col(&["sex", "gender"]);
        let i_city = col(&["city", "place"]);
        let i_country = col(&["country"]);
        let i_latd = col(&["latdeg", "lat"]);
        let i_latm = col(&["latmt", "latmin"]);
        let i_ns = col(&["textns", "noso", "ns"]);
        let i_lond = col(&["longdeg", "londeg", "lon"]);
        let i_lonm = col(&["longmt", "lonmin"]);
        let i_ew = col(&["textew", "eawe", "ew"]);
        let i_gmt = col(&["gmtdiff", "gmtdif", "tz"]);

        for row in lines {
            let cols = split_csv_line(row);
            let get = |idx: Option<usize>| idx.and_then(|i| cols.get(i)).map(|s| s.trim()).unwrap_or("");
            let name = get(Some(i_name));
            if name.is_empty() {
                continue;
            }
            let year: i32 = get(i_year).parse().unwrap_or(1995);
            let month: u32 = get(i_month).parse::<u32>().unwrap_or(1).clamp(1, 12);
            let day: u32 = get(i_day).parse::<u32>().unwrap_or(1).clamp(1, 31);
            let mut hour: u32 = get(i_hour).parse::<u32>().unwrap_or(12).clamp(0, 23);
            let ampm = get(i_ampm).to_uppercase();
            if (ampm == "2" || ampm == "PM") && hour < 12 {
                hour += 12;
            } else if (ampm == "1" || ampm == "AM") && hour == 12 {
                hour = 0;
            }
            let minute: u32 = get(i_min).parse::<u32>().unwrap_or(0).clamp(0, 59);
            let mut lat = get(i_latd).parse::<f64>().unwrap_or(28.6139) + get(i_latm).parse::<f64>().unwrap_or(0.0) / 60.0;
            if get(i_ns).to_uppercase().starts_with('S') {
                lat = -lat.abs();
            }
            let mut lon = get(i_lond).parse::<f64>().unwrap_or(77.2090) + get(i_lonm).parse::<f64>().unwrap_or(0.0) / 60.0;
            if get(i_ew).to_uppercase().starts_with('W') {
                lon = -lon.abs();
            }
            let sex = get(i_sex);
            let gender = if sex == "2" || sex.eq_ignore_ascii_case("f") || sex.eq_ignore_ascii_case("female") {
                "Female"
            } else {
                "Male"
            };
            profiles.push(BirthProfile {
                name: name.to_string(),
                gender: gender.into(),
                year,
                month,
                day,
                hour,
                minute,
                second: 0,
                place: if get(i_city).is_empty() { "New Delhi".into() } else { get(i_city).into() },
                country: if get(i_country).is_empty() { "India".into() } else { get(i_country).into() },
                latitude: lat,
                longitude: lon,
                tz_offset_hours: parse_tz(get(i_gmt)),
                notes: format!("Imported from table {tbl}"),
            });
        }
    }
    Some(JkpImportReport {
        format_detected: format!("{fmt_label} (via mdb-export)"),
        tables_found: tables,
        notes: format!("Parsed {} profile record(s) from Jet database.", profiles.len()),
        profiles,
    })
}

fn parse_tz(s: &str) -> f64 {
    let clean = s.trim();
    if clean.is_empty() {
        return 5.5;
    }
    if let Some((h_s, m_s)) = clean.split_once(':').or_else(|| clean.split_once('.')) {
        let sign = if h_s.trim().starts_with('-') { -1.0 } else { 1.0 };
        let h: f64 = h_s.trim().trim_start_matches(['+', '-']).parse().unwrap_or(5.0);
        let m_val: f64 = m_s.trim().parse().unwrap_or(30.0);
        let mins = if clean.contains(':') || m_s.len() == 2 { m_val / 60.0 } else { m_val / 10.0 };
        return sign * (h + mins);
    }
    clean.parse().unwrap_or(5.5)
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn scan_jet_offline(data: &[u8], fmt_label: &str) -> JkpImportReport {
    let page_size = if data[0x14] == 0 { 2048usize } else { 4096usize };
    let num_pages = data.len() / page_size;
    let mut tdef_pages = 0usize;
    let mut data_pages = 0usize;
    let mut discovered_cols = Vec::<String>::new();
    let known_fields = [
        "Name", "Sex", "Day", "Month", "Year", "Hour", "Minutes", "AMPM",
        "City", "Country", "LatDeg", "LatMT", "TextNS", "LongDeg", "LongMT",
        "TextEW", "GMTDIFF", "HoroMode",
    ];
    for p in 0..num_pages {
        let pg = &data[p * page_size..(p + 1) * page_size];
        match pg[0] {
            1 => data_pages += 1,
            2 => tdef_pages += 1,
            _ => {}
        }
        let s = String::from_utf8_lossy(pg);
        for f in known_fields {
            if s.contains(f) && !discovered_cols.iter().any(|x| x == f) {
                discovered_cols.push(f.to_string());
            }
        }
    }
    JkpImportReport {
        format_detected: fmt_label.into(),
        tables_found: discovered_cols,
        profiles: Vec::new(),
        notes: format!("Valid MS Jet database ({num_pages} pages, {tdef_pages} table defs, {data_pages} data pages)."),
    }
}

/// Lists all `.jkd`, `.jkp`, `.json`, `.mdb` files found locally.
pub fn discover_local_databases() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(h) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let hp = PathBuf::from(h);
        dirs.push(hp.join("Documents").join("AstroExplorer"));
        if let Some(cfg_dir) = crate::config::AppConfig::config_path().parent() {
            dirs.push(cfg_dir.to_path_buf());
        }
    }
    let mut found = Vec::new();
    for d in dirs {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() {
                    if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
                        let el = ext.to_lowercase();
                        if matches!(el.as_str(), "jkd" | "jkp" | "json" | "mdb") && !found.contains(&p) {
                            found.push(p);
                        }
                    }
                }
            }
        }
    }
    found.sort();
    found
}
