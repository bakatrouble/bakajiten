//! Update installer planning (port of C++ `UpdateInstaller`):
//! decide how a downloaded asset replaces the running app —
//! swap in place, run the staged copy, or hand off to a helper
//! that swaps after exit (Windows) / bundle swap (macOS).

use std::path::{Path, PathBuf};

pub mod unpack;

use unpack::{unpack_tar_gz, unpack_zip};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payload {
    Zip,
    Tarball,
    Executable,
}

pub fn payload_kind(asset_path: &str) -> Payload {
    let lower = asset_path.to_lowercase();
    if lower.ends_with(".zip") {
        Payload::Zip
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        Payload::Tarball
    } else {
        Payload::Executable
    }
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub program: String,
    pub args: Vec<String>,
    pub installed_path: String,
    pub replaces_running: bool,
}

fn app_file() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

fn staging_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(name)
}

/// Fresh stage every run: a crashed previous attempt must not
/// linger (nothing else uses these directories).
fn fresh_stage(name: &str) -> Result<PathBuf, String> {
    let dir = staging_dir(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)
            .map_err(|_| format!("Cannot clear {}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|_| format!("Cannot create {}", dir.display()))?;
    Ok(dir)
}

fn replace_file(from: &Path, to: &Path) -> Result<(), String> {
    let same = std::path::absolute(from).ok() == std::path::absolute(to).ok()
        && std::path::absolute(from).is_ok();
    if same {
        return Ok(()); // Downloaded straight over the running file.
    }
    let _ = std::fs::remove_file(to);
    if std::fs::rename(from, to).is_err() {
        // Cross-volume: rename cannot do it; copy instead.
        std::fs::copy(from, to).map_err(|_| format!("Cannot replace {}", to.display()))?;
        let _ = std::fs::remove_file(from);
    }
    Ok(())
}

pub(crate) fn dir_writable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if meta.permissions().readonly() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o222 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[cfg(unix)]
pub(crate) fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = std::fs::metadata(path) {
        let mut perms = meta.permissions();
        perms.set_mode(perms.mode() | 0o111);
        let _ = std::fs::set_permissions(path, perms);
    }
}

#[cfg(not(unix))]
pub(crate) fn make_executable(_path: &Path) {}

/// Windows swap helper (port of the C++ batch script): waits for
/// our own exit (the exe is locked until then), moves every staged
/// file but itself over the install, relaunches, deletes itself.
/// Output lands in %TEMP%\bakajiten-update.log. Placeholders are
/// substituted after formatting so cmd `%` syntax stays literal.
pub fn swap_script(staged_dir: &str, app_dir: &str, pid: u32) -> String {
    #[cfg(windows)]
    let (staged, dest) = (
        staged_dir.replace('/', "\\"),
        app_dir.replace('/', "\\"),
    );
    #[cfg(not(windows))]
    let (staged, dest) = (staged_dir.to_string(), app_dir.to_string());
    let text = r#"@echo off
echo [%date% %time%] bakajiten update start (pid __PID__, staged __STAGED__) >> "%TEMP%\bakajiten-update.log" 2>&1
call :swap >> "%TEMP%\bakajiten-update.log" 2>&1
set swaperr=%errorlevel%
echo [%date% %time%] bakajiten update finished (swap exit %swaperr%) >> "%TEMP%\bakajiten-update.log" 2>&1
del "%~f0" & exit /b %swaperr%
:swap
:wait
tasklist /FI "PID eq __PID__" 2>nul | find "__PID__" >nul
if not errorlevel 1 (timeout /t 1 /nobreak >nul & goto wait)
set tries=0
:move
for %%f in ("__STAGED__\*") do if /i not "%%~nxf"=="update.cmd" move /y "%%f" "__DEST__\"
if not errorlevel 1 goto moved
set /a tries+=1
echo [%date% %time%] move failed (try %tries%), retrying
if %tries% lss 5 (timeout /t 1 /nobreak >nul & goto move)
echo [%date% %time%] move failed after %tries% tries, giving up
exit /b 1
:moved
start "" "__DEST__\bakajiten.exe"
exit /b 0
"#
    .replace('\n', "\r\n");
    text.replace("__PID__", &pid.to_string())
        .replace("__STAGED__", &staged)
        .replace("__DEST__", &dest)
}

pub fn plan(asset_path: &str) -> Result<Plan, String> {
    let app_file = app_file();
    let app_dir = app_file
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let writable = dir_writable(&app_dir);
    let staging = fresh_stage("bakajiten-update")?;
    let blob = std::fs::read(asset_path)
        .map_err(|_| format!("Cannot read {asset_path}"))?;

    match payload_kind(asset_path) {
        Payload::Tarball => {
            // linux-static ships one binary at the archive top level.
            unpack_tar_gz(&blob, &staging)?;
            let staged = staging.join(app_file.file_name().unwrap_or_default());
            if !staged.is_file() {
                return Err(format!(
                    "Update archive has no {}",
                    app_file.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            if writable {
                replace_file(&staged, &app_file)?;
                make_executable(&app_file);
                return Ok(Plan {
                    program: app_file.to_string_lossy().into_owned(),
                    args: Vec::new(),
                    installed_path: app_file.to_string_lossy().into_owned(),
                    replaces_running: true,
                });
            }
            let staged = staged.to_string_lossy().into_owned();
            Ok(Plan {
                program: staged.clone(),
                args: Vec::new(),
                installed_path: staged,
                replaces_running: false,
            })
        }
        Payload::Zip => {
            unpack_zip(&blob, &staging)?;
            if cfg!(windows) {
                // The running exe is locked: stage, then swap after exit.
                if !writable {
                    return Err(format!(
                        "Cannot write to {} (rerun as administrator?)",
                        app_dir.display()
                    ));
                }
                let script = staging.join("update.cmd");
                std::fs::write(
                    &script,
                    swap_script(
                        &staging.to_string_lossy(),
                        &app_dir.to_string_lossy(),
                        std::process::id(),
                    ),
                )
                .map_err(|_| format!("Cannot write {}", script.display()))?;
                return Ok(Plan {
                    program: String::from("cmd.exe"),
                    args: vec![
                        String::from("/c"),
                        script.to_string_lossy().into_owned(),
                    ],
                    installed_path: app_dir.to_string_lossy().into_owned(),
                    replaces_running: false,
                });
            }
            if cfg!(target_os = "macos") {
                // The zip carries the bundle at its top level.
                let staged = staging
                    .read_dir()
                    .map_err(|e| e.to_string())?
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| {
                        p.is_dir()
                            && p.extension()
                                .is_some_and(|x| x.eq_ignore_ascii_case("app"))
                    })
                    .ok_or_else(|| String::from("Update archive has no .app bundle"))?;
                let bundle = app_dir
                    .parent()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_default();
                if writable {
                    let backup = {
                        let mut s = bundle.clone().into_os_string();
                        s.push(".bakajiten-prev");
                        PathBuf::from(s)
                    };
                    if backup.exists() {
                        let _ = std::fs::remove_dir_all(&backup);
                    }
                    let moved_old = std::fs::rename(&bundle, &backup).is_ok();
                    if !moved_old || std::fs::rename(&staged, &bundle).is_err() {
                        if !bundle.exists() && backup.exists() {
                            let _ = std::fs::rename(&backup, &bundle);
                        }
                        return Err(format!("Cannot replace {}", bundle.display()));
                    }
                    let _ = std::fs::remove_dir_all(&backup);
                    let exe = bundle
                        .join("Contents/MacOS")
                        .join(app_file.file_name().unwrap_or_default());
                    make_executable(&exe);
                    return Ok(Plan {
                        program: String::from("/usr/bin/open"),
                        args: vec![bundle.to_string_lossy().into_owned()],
                        installed_path: bundle.to_string_lossy().into_owned(),
                        replaces_running: true,
                    });
                }
                let staged = staged.to_string_lossy().into_owned();
                return Ok(Plan {
                    program: String::from("/usr/bin/open"),
                    args: vec![staged.clone()],
                    installed_path: staged,
                    replaces_running: false,
                });
            }
            Err(String::from(
                "Zip updates are for the Windows and macOS builds",
            ))
        }
        Payload::Executable => {
            // Bare executable (AppImage and friends): replace when
            // the install dir allows it, else run the download in place.
            if writable {
                replace_file(Path::new(asset_path), &app_file)?;
                make_executable(&app_file);
                Ok(Plan {
                    program: app_file.to_string_lossy().into_owned(),
                    args: Vec::new(),
                    installed_path: app_file.to_string_lossy().into_owned(),
                    replaces_running: true,
                })
            } else {
                Ok(Plan {
                    program: asset_path.to_string(),
                    args: Vec::new(),
                    installed_path: asset_path.to_string(),
                    replaces_running: false,
                })
            }
        }
    }
}

/// Self-swap test hook (C++ `planSelfSwap`): stage a copy of our
/// own binary as the payload, so the restart-with-replacement
/// path is exercised without a release.
pub fn plan_self_swap() -> Result<Plan, String> {
    let app_file = app_file();
    let app_dir = app_file
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let staging = fresh_stage("bakajiten-selftest")?;
    let staged = staging.join(app_file.file_name().unwrap_or_default());
    std::fs::copy(&app_file, &staged)
        .map_err(|_| format!("Cannot stage {}", staged.display()))?;
    if cfg!(windows) {
        if !dir_writable(&app_dir) {
            return Err(format!(
                "Cannot write to {} (rerun as administrator?)",
                app_dir.display()
            ));
        }
        let script = staging.join("update.cmd");
        std::fs::write(
            &script,
            swap_script(
                &staging.to_string_lossy(),
                &app_dir.to_string_lossy(),
                std::process::id(),
            ),
        )
        .map_err(|_| format!("Cannot write {}", script.display()))?;
        return Ok(Plan {
            program: String::from("cmd.exe"),
            args: vec![
                String::from("/c"),
                script.to_string_lossy().into_owned(),
            ],
            installed_path: app_dir.to_string_lossy().into_owned(),
            replaces_running: false,
        });
    }
    // Unix replaces the running image in place, like a bare-executable update.
    plan(&staged.to_string_lossy())
}
