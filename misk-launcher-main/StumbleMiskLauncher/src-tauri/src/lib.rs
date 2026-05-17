use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
mod inject;

const DLL_URL: &str =
    "https://github.com/wirtea/misk-loader-files/releases/download/2.5.5/Mysora.dll";
const STEAM_APP_ID: &str = "1677740";
const TARGET_PROCESS: &str = "Stumble Guys.exe";

#[derive(Clone, Serialize)]
struct StatusEvent {
    stage: String,
    message: String,
    level: String, // "info" | "ok" | "error"
}

fn emit(app: &AppHandle, stage: &str, message: &str, level: &str) {
    let _ = app.emit(
        "status",
        StatusEvent {
            stage: stage.to_string(),
            message: message.to_string(),
            level: level.to_string(),
        },
    );
}

#[cfg(windows)]
fn download_dll(app: &AppHandle) -> Result<PathBuf, String> {
    emit(app, "download", "Downloading Mysora.dll…", "info");
    let resp = reqwest::blocking::Client::builder()
        .user_agent("StumbleMiskLauncher/1.0")
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?
        .get(DLL_URL)
        .send()
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Download failed: HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().map_err(|e| format!("Read body failed: {e}"))?;

    let mut path = std::env::temp_dir();
    path.push("Mysora.dll");
    std::fs::write(&path, &bytes).map_err(|e| format!("Write temp failed: {e}"))?;
    emit(
        app,
        "download",
        &format!("Downloaded {} KB", bytes.len() / 1024),
        "ok",
    );
    Ok(path)
}

#[cfg(windows)]
fn find_target_pid() -> Option<u32> {
    use sysinfo::{ProcessRefreshKind, RefreshKind, System};
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
    );
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let target_lower = TARGET_PROCESS.to_lowercase();
    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_lowercase();
        if name == target_lower || name == "stumble guys.exe" {
            return Some(pid.as_u32());
        }
    }
    None
}

#[cfg(windows)]
fn launch_steam_game(app: &AppHandle) -> Result<(), String> {
    use std::process::Command;
    emit(app, "steam", "Launching Stumble Guys via Steam…", "info");
    let url = format!("steam://rungameid/{}", STEAM_APP_ID);
    Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .map_err(|e| format!("Failed to launch Steam: {e}"))?;
    Ok(())
}

#[cfg(windows)]
fn wait_for_process(app: &AppHandle, timeout_secs: u64) -> Result<u32, String> {
    let start = std::time::Instant::now();
    let mut announced = false;
    loop {
        if let Some(pid) = find_target_pid() {
            // Give the game ~3 seconds after appearing so the runtime is initialized.
            std::thread::sleep(Duration::from_secs(3));
            return Ok(pid);
        }
        if start.elapsed().as_secs() >= timeout_secs {
            return Err("Timed out waiting for Stumble Guys to start".into());
        }
        if !announced {
            emit(app, "wait", "Waiting for Stumble Guys window…", "info");
            announced = true;
        }
        std::thread::sleep(Duration::from_millis(750));
    }
}

#[tauri::command]
async fn launch(app: AppHandle) -> Result<(), String> {
    // Run the whole pipeline on a blocking thread so we don't block the UI thread.
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || run_pipeline(&app_clone))
        .await
        .map_err(|e| format!("Internal error: {e}"))?;

    match result {
        Ok(()) => {
            emit(&app, "done", "Injected ✓ — closing in 2s", "ok");
            let app_for_exit = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(2000));
                app_for_exit.exit(0);
            });
            Ok(())
        }
        Err(e) => {
            emit(&app, "error", &e, "error");
            Err(e)
        }
    }
}

#[cfg(windows)]
fn is_running_under_wine() -> bool {
    use windows::core::{s, PCSTR};
    use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    unsafe {
        match GetModuleHandleA(s!("ntdll.dll")) {
            Ok(ntdll) => {
                GetProcAddress(ntdll, PCSTR(b"wine_get_version\0".as_ptr())).is_some()
            }
            Err(_) => false,
        }
    }
}

// ─── Embedded Linux helpers (single-binary distribution) ────────────────────
// The injector .exe and run.sh are baked into the binary at compile time so
// the user only has to download ONE file. On Launch we drop them into the
// per-user cache dir and run from there.
#[cfg(not(windows))]
const EMBEDDED_INJECTOR_EXE: &[u8] =
    include_bytes!("../../linux/stumble-misk-inject.exe");
#[cfg(not(windows))]
const EMBEDDED_RUN_SH: &[u8] = include_bytes!("../../linux/run.sh");

#[cfg(not(windows))]
fn cache_dir() -> Result<PathBuf, String> {
    use std::ffi::OsString;
    let base: OsString = std::env::var_os("XDG_CACHE_HOME")
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                let mut p = PathBuf::from(h);
                p.push(".cache");
                p.into_os_string()
            })
        })
        .ok_or_else(|| "Neither $XDG_CACHE_HOME nor $HOME is set".to_string())?;
    let mut p = PathBuf::from(base);
    p.push("stumble-misk");
    std::fs::create_dir_all(&p).map_err(|e| format!("mkdir cache: {e}"))?;
    Ok(p)
}

#[cfg(not(windows))]
fn extract_helpers(app: &AppHandle) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = cache_dir()?;
    let inj = dir.join("stumble-misk-inject.exe");
    let sh = dir.join("run.sh");
    // Always overwrite — the binary IS the source of truth, and rewriting is
    // ~20KB so it costs nothing. This way upgrades just work.
    std::fs::write(&inj, EMBEDDED_INJECTOR_EXE)
        .map_err(|e| format!("write injector: {e}"))?;
    std::fs::write(&sh, EMBEDDED_RUN_SH).map_err(|e| format!("write run.sh: {e}"))?;
    let mut perms = std::fs::metadata(&sh).map_err(|e| e.to_string())?.permissions();
    perms.set_mode(0o755);
    let _ = std::fs::set_permissions(&sh, perms);
    emit(
        app,
        "extract",
        &format!("Extracted helpers to {}", dir.display()),
        "info",
    );
    Ok(sh)
}

// On first successful injection, drop a `launch-misk` symlink into
// ~/.local/bin (already on PATH for most distros) and a desktop entry so the
// app shows up in launchers. Both are best-effort — failures are logged but
// never break the run.
#[cfg(not(windows))]
fn install_launch_shortcut(app: &AppHandle) {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let home = match std::env::var_os("HOME") {
        Some(h) => PathBuf::from(h),
        None => return,
    };

    // 1. Symlink into ~/.local/bin/launch-misk (idempotent).
    let bin_dir = home.join(".local").join("bin");
    if std::fs::create_dir_all(&bin_dir).is_ok() {
        let link = bin_dir.join("launch-misk");
        let needs_update = match std::fs::read_link(&link) {
            Ok(target) => target != exe,
            Err(_) => true,
        };
        if needs_update {
            let _ = std::fs::remove_file(&link);
            if std::os::unix::fs::symlink(&exe, &link).is_ok() {
                emit(
                    app,
                    "install",
                    &format!("Installed shortcut: {} (run `launch-misk` next time)",
                             link.display()),
                    "ok",
                );
            }
        }
    }

    // 2. Desktop entry so it shows up in the app launcher.
    let apps_dir = home.join(".local").join("share").join("applications");
    if std::fs::create_dir_all(&apps_dir).is_ok() {
        let desktop = apps_dir.join("stumble-misk.desktop");
        let body = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Stumble Misk\n\
             Comment=Stumble Misk Launcher\n\
             Exec={}\n\
             Terminal=false\n\
             Categories=Game;\n",
            exe.display()
        );
        let _ = std::fs::write(&desktop, body);
    }
}

#[cfg(not(windows))]
fn run_pipeline(app: &AppHandle) -> Result<(), String> {
    // On Linux we don't do the injection in-process — Stumble Guys runs inside
    // a Proton/Wine prefix, so we shell out to the embedded run.sh (extracted
    // to the per-user cache dir on each launch). The script uses protontricks
    // to find the right in-Wine PID, then launches our injector .exe inside
    // that same prefix. We stream its stdout/stderr into the UI status feed.
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    emit(app, "extract", "Preparing helpers…", "info");
    let script = extract_helpers(app)?;

    emit(app, "download", "Starting injection pipeline…", "info");

    let mut child = Command::new("bash")
        .arg(&script)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn bash: {e}"))?;

    // Stream stdout + stderr line-by-line into the status feed.
    let pump = |reader: Box<dyn std::io::Read + Send>, app: AppHandle, level: &'static str| {
        std::thread::spawn(move || {
            let buf = BufReader::new(reader);
            for line in buf.lines().map_while(Result::ok) {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let stage = if trimmed.contains("inject") {
                    "inject"
                } else if trimmed.contains("Steam") || trimmed.contains("steam") {
                    "steam"
                } else if trimmed.contains("Download") || trimmed.contains("download") {
                    "download"
                } else if trimmed.contains("PID") || trimmed.contains("pid") {
                    "detect"
                } else {
                    "wait"
                };
                emit(&app, stage, trimmed, level);
            }
        });
    };
    if let Some(out) = child.stdout.take() {
        pump(Box::new(out), app.clone(), "info");
    }
    if let Some(err) = child.stderr.take() {
        pump(Box::new(err), app.clone(), "info");
    }

    let status = child.wait().map_err(|e| format!("wait: {e}"))?;
    if !status.success() {
        return Err(format!(
            "Injection failed (exit {}). Make sure Stumble Guys is running and \
             protontricks is installed (see status above for details).",
            status.code().unwrap_or(-1)
        ));
    }
    emit(app, "inject", "Injection succeeded.", "ok");
    install_launch_shortcut(app);
    Ok(())
}

#[cfg(windows)]
fn run_pipeline(app: &AppHandle) -> Result<(), String> {
    if is_running_under_wine() {
        emit(
            app,
            "wine",
            "Wine/Proton detected — injection is experimental here. \
             Make sure Steam + Stumble Guys + this launcher all run in the SAME Wine prefix.",
            "info",
        );
    }

    let dll_path = download_dll(app)?;

    let pid = match find_target_pid() {
        Some(pid) => {
            emit(app, "detect", "Stumble Guys is already running.", "ok");
            pid
        }
        None => {
            launch_steam_game(app)?;
            wait_for_process(app, 90)?
        }
    };

    emit(
        app,
        "inject",
        &format!("Injecting into PID {pid}…"),
        "info",
    );

    inject::inject_dll(pid, &dll_path).map_err(|e| format!("Injection failed: {e}"))?;

    emit(app, "inject", "Injection succeeded.", "ok");
    Ok(())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        // Try xdg-open first, then fall back to the common browsers.
        let openers = ["xdg-open", "x-www-browser", "gio", "firefox", "chromium", "google-chrome"];
        for prog in &openers {
            let mut cmd = std::process::Command::new(prog);
            if *prog == "gio" {
                cmd.arg("open");
            }
            cmd.arg(&url);
            if cmd.spawn().is_ok() {
                return Ok(());
            }
        }
        Err("Could not find a browser opener (install xdg-utils).".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![launch, open_url])
        .setup(|app| {
            // Make the window visible (in case the JS side fails for some reason).
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
