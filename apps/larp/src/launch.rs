//! `larp launch`: start the title from a package folder without Windows
//! PowerShell in front of it.
//!
//! The package layout is the one `bin\launch.ps1` uses: `game-dir.txt`,
//! `options.ini`, `user.env` and optional `user.ps1`, with the cache, saves,
//! settings and logs under the package. The settings are read and the child
//! is started with `run --execute` arguments and environment (the Nacho
//! Cheese RX 9060 XT profile by default, overridden by `options.ini` and
//! `user.env`), and its stdout and stderr go to `logs\play.log` and
//! `logs\play.log.err` as before; the error stream is merged into `play.log`
//! when the child exits.
//!
//! `user.ps1` is arbitrary PowerShell: when it exists the launcher hands the
//! whole start to `bin\launch.ps1`, which runs it as it always did.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// Options read from `options.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub frame_rate: String,
    pub stream_budget: String,
    pub fsr_fg_version: String,
    pub warnings: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            // Auto: no forced frame rate or budget; Play Nacho Cheese.exe resolves
            // the profile from the detected GPU (options.ini / user.env override).
            frame_rate: "auto".into(),
            stream_budget: "auto".into(),
            fsr_fg_version: "default".into(),
            warnings: Vec::new(),
        }
    }
}

/// One environment change, applied in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvOp {
    Set(String, String),
    Remove(String),
}

/// The `run` arguments and environment a launch resolves to. `clear` names
/// the inherited variables removed before `env` is applied in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub title: PathBuf,
    pub args: Vec<String>,
    pub clear: Vec<String>,
    pub env: Vec<EnvOp>,
    pub comments: Vec<String>,
}

impl LaunchPlan {
    /// The value `name` ends up with after `env` is applied in order, case-
    /// insensitively as Windows environment names are compared.
    #[cfg(test)]
    pub fn effective(&self, name: &str) -> Option<&str> {
        let mut value = None;
        for op in &self.env {
            match op {
                EnvOp::Set(n, v) if n.eq_ignore_ascii_case(name) => value = Some(v.as_str()),
                EnvOp::Remove(n) if n.eq_ignore_ascii_case(name) => value = None,
                _ => {}
            }
        }
        value
    }
}

/// Read a package text file the way `Get-Content` does for this launcher:
/// UTF-8 (with or without BOM), UTF-16 with a BOM, else the Windows ANSI code
/// page (or lossy UTF-8 off Windows). Never fails on non-UTF-8 bytes.
fn read_text(path: &Path) -> io::Result<String> {
    Ok(decode_text(&fs::read(path)?))
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => decode_ansi(bytes),
    }
}

#[cfg(windows)]
fn decode_ansi(bytes: &[u8]) -> String {
    use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};
    let lossy = || String::from_utf8_lossy(bytes).into_owned();
    let Ok(len) = i32::try_from(bytes.len()) else {
        return lossy();
    };
    // SAFETY: sizing call, then a call with room for `n` wide units.
    let wide = unsafe {
        let n = MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0);
        if n <= 0 {
            return lossy();
        }
        let mut wide = vec![0u16; n as usize];
        MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), n);
        wide
    };
    String::from_utf16_lossy(&wide)
}

#[cfg(not(windows))]
fn decode_ansi(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Parse `options.ini` text. Missing keys keep the defaults in [`Options`].
/// Unknown keys and malformed lines are skipped with a warning, as
/// `launch.ps1` does; an out-of-range value is an error.
pub fn parse_options(text: &str) -> Result<Options> {
    let mut opt = Options::default();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let before = line.split([';', '#']).next().unwrap_or("");
        let t = before.trim();
        if t.is_empty() {
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            opt.warnings.push(format!(
                "options.ini: skipped, not a key = value line: {line}"
            ));
            continue;
        };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim().to_ascii_lowercase();
        match k.as_str() {
            "frame_rate" => opt.frame_rate = v,
            "stream_budget" => opt.stream_budget = v,
            "fsr_fg_version" => opt.fsr_fg_version = v,
            _ => {
                opt.warnings.push(format!(
                    "options.ini: skipped, not an option of this version: {line}"
                ));
                continue;
            }
        }
    }
    if !matches!(opt.frame_rate.as_str(), "auto" | "30" | "40" | "60") {
        bail!(
            "options.ini: frame_rate is auto, 30, 40 or 60, not {}",
            opt.frame_rate
        );
    }
    if !valid_stream_budget(&opt.stream_budget) {
        bail!(
            "options.ini: stream_budget is auto, default or a number of MB (as 2000), not {}",
            opt.stream_budget
        );
    }
    if !valid_fsr_fg_version(&opt.fsr_fg_version) {
        bail!(
            "options.ini: fsr_fg_version is default or a version (as 3.1), not {}",
            opt.fsr_fg_version
        );
    }
    Ok(opt)
}

fn valid_stream_budget(value: &str) -> bool {
    value == "default"
        || value == "auto"
        || (value.len() <= 7
            && value
                .as_bytes()
                .first()
                .is_some_and(|b| (b'1'..=b'9').contains(b))
            && value.bytes().all(|b| b.is_ascii_digit()))
}

fn valid_fsr_fg_version(value: &str) -> bool {
    if value == "default" {
        return true;
    }
    let parts: Vec<&str> = value.split('.').collect();
    (1..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Parse `user.env` text: `NAME=value` lines, taken as written (nothing in
/// them is run); `#` or `;` starts a comment line. A quoted value loses its
/// surrounding quotes; an empty value removes the variable.
pub fn parse_user_env(text: &str) -> (Vec<EnvOp>, Vec<String>) {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        let Some(eq) = line.find('=') else {
            warnings.push(format!("user.env: skipped, not NAME=value: {line}"));
            continue;
        };
        let name = line[..eq].trim();
        let valid = {
            let mut bytes = name.bytes();
            match bytes.next() {
                Some(b) if b.is_ascii_alphabetic() || b == b'_' => {
                    bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
                }
                _ => false,
            }
        };
        if !valid {
            warnings.push(format!("user.env: skipped, not NAME=value: {line}"));
            continue;
        }
        let raw = line[eq + 1..].trim();
        let value = if raw.len() >= 2
            && ((raw.starts_with('"') && raw.ends_with('"'))
                || (raw.starts_with('\'') && raw.ends_with('\'')))
        {
            &raw[1..raw.len() - 1]
        } else {
            raw
        };
        if value.is_empty() {
            entries.push(EnvOp::Remove(name.to_owned()));
        } else {
            entries.push(EnvOp::Set(name.to_owned(), value.to_owned()));
        }
    }
    (entries, warnings)
}

/// The package folder a launcher started from `exe` uses: the folder above
/// `bin\` when the executable sits in `bin\`, else the current folder.
pub fn default_package(exe: &Path, current_dir: &Path) -> PathBuf {
    if let Some(parent) = exe.parent() {
        let is_bin = parent
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("bin"));
        if is_bin {
            if let Some(package) = parent.parent() {
                return package.to_path_buf();
            }
        }
    }
    current_dir.to_path_buf()
}

/// Build the launch plan for `package`.
pub fn plan(
    package: &Path,
    console_series_s: bool,
    intro: bool,
    inherited: &[(OsString, OsString)],
) -> Result<LaunchPlan> {
    let package = package.to_path_buf();
    let bin = package.join("bin");
    let game_file = package.join("game-dir.txt");
    if !game_file.is_file() {
        bail!("no {}: run configure.cmd first", game_file.display());
    }
    let game_text =
        read_text(&game_file).with_context(|| format!("reading {}", game_file.display()))?;
    let game_dir = game_text
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches('\u{feff}')
        .trim();
    if game_dir.is_empty() {
        bail!("{} is empty: run configure.cmd first", game_file.display());
    }
    let title = Path::new(game_dir).join("game_scarlett_master.exe");
    if !title.is_file() {
        bail!("no game at {}: run configure.cmd again", title.display());
    }
    let title = std::path::absolute(&title).unwrap_or(title);

    let ini = package.join("options.ini");
    let opt = if ini.is_file() {
        let text = read_text(&ini).with_context(|| format!("reading {}", ini.display()))?;
        parse_options(&text)?
    } else {
        Options::default()
    };
    let mut comments = Vec::new();
    comments.extend(opt.warnings.iter().cloned());

    // Only these switches: none taken over from the shell this was started in.
    let mut clear: Vec<String> = inherited
        .iter()
        .filter(|(k, _)| {
            k.to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("LARP_")
        })
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    clear.sort();
    clear.dedup();

    // Neutral defaults (no GPU assumptions): the GPU profile is resolved by the
    // launcher, or set in options.ini / user.env. `user.env` (below) overrides
    // any of these, including removing one with an empty value.
    let mut env: Vec<EnvOp> = vec![
        EnvOp::Set(
            "LARP_CACHE_DIR".into(),
            package.join("cache").display().to_string(),
        ),
        EnvOp::Set(
            "LARP_DATA_DIR".into(),
            package.join("data").display().to_string(),
        ),
        EnvOp::Set(
            "LARP_DLSS_PATH".into(),
            bin.join("dlss").display().to_string(),
        ),
        EnvOp::Set(
            "LARP_FSR_PATH".into(),
            bin.join("fsr").display().to_string(),
        ),
        EnvOp::Set("LARP_DS_TRIGGERS".into(), "1".into()),
        EnvOp::Set("LARP_CONTROLS".into(), "pad".into()),
        EnvOp::Set("LARP_PROMPTS".into(), "xbox".into()),
        EnvOp::Set("LARP_TRAINER".into(), "1".into()),
        EnvOp::Set("LARP_PIPELINE_WAIT_MS".into(), "8".into()),
        EnvOp::Set("LARP_HITCH_MS".into(), "50".into()),
    ];
    if opt.frame_rate != "auto" {
        env.push(EnvOp::Set("LARP_FRAME_RATE".into(), opt.frame_rate.clone()));
    }
    if opt.fsr_fg_version != "default" {
        env.push(EnvOp::Set(
            "LARP_FSR_FG_VERSION".into(),
            opt.fsr_fg_version.clone(),
        ));
    }
    let user_env = package.join("user.env");
    if user_env.is_file() {
        match read_text(&user_env) {
            Ok(text) => {
                let (entries, warnings) = parse_user_env(&text);
                comments.extend(warnings);
                env.extend(entries);
            }
            Err(e) => comments.push(format!("user.env: {e} The game starts all the same.")),
        }
    }

    let mut args: Vec<String> = vec![
        "run".into(),
        title.display().to_string(),
        "--execute".into(),
    ];
    if console_series_s {
        args.push("--console".into());
        args.push("series-s".into());
    }
    if opt.stream_budget != "default" && opt.stream_budget != "auto" {
        args.push("--stream-budget".into());
        args.push(opt.stream_budget.clone());
    }
    args.push("--".into());
    if !intro {
        args.push("-skipToIIS".into());
    }
    comments.push(format!(
        "options.ini: {} frames a second, stream budget {}, FSR frame generation version {}",
        opt.frame_rate, opt.stream_budget, opt.fsr_fg_version
    ));
    Ok(LaunchPlan {
        title,
        args,
        clear,
        env,
        comments,
    })
}

/// Start the title from `package` and return its exit code. With `print_only`
/// the resolved command is printed and nothing is started.
pub fn run(
    package: Option<PathBuf>,
    console_series_s: bool,
    intro: bool,
    print_only: bool,
) -> Result<i32> {
    let exe = std::env::current_exe().context("finding the running larp.exe")?;
    let cwd = std::env::current_dir().context("reading the current folder")?;
    let package = package.unwrap_or_else(|| default_package(&exe, &cwd));
    let package = std::path::absolute(&package)
        .with_context(|| format!("opening package folder {}", package.display()))?;
    let inherited: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let plan = plan(&package, console_series_s, intro, &inherited)?;

    // Arbitrary PowerShell in user.ps1: hand the start to launch.ps1, which
    // runs it before starting the title as it always did.
    let user_ps1 = package.join("user.ps1");
    let launch_ps1 = package.join("bin").join("launch.ps1");
    if user_ps1.is_file() && launch_ps1.is_file() && !print_only {
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
        cmd.arg(&launch_ps1);
        if console_series_s {
            cmd.arg("-SeriesS");
        }
        if intro {
            cmd.arg("-Intro");
        }
        cmd.current_dir(&package);
        let status = cmd
            .status()
            .context("starting bin\\launch.ps1 for user.ps1")?;
        return Ok(status.code().unwrap_or(1));
    }

    if user_ps1.is_file() && !launch_ps1.is_file() {
        println!("user.ps1: bin\\launch.ps1 is missing: user.ps1 is not run");
    }

    let log = package.join("logs").join("play.log");
    let err_log = package.join("logs").join("play.log.err");
    if print_only {
        println!("package: {}", package.display());
        println!("title:   {}", plan.title.display());
        println!("command: {} {}", exe.display(), plan.args.join(" "));
        for name in &plan.clear {
            println!("env -{name}");
        }
        for op in &plan.env {
            match op {
                EnvOp::Set(name, value) => println!("env {name}={value}"),
                EnvOp::Remove(name) => println!("env -{name}"),
            }
        }
        for line in &plan.comments {
            println!("{line}");
        }
        return Ok(0);
    }

    fs::create_dir_all(package.join("cache"))
        .with_context(|| format!("creating {}", package.join("cache").display()))?;
    fs::create_dir_all(package.join("data"))
        .with_context(|| format!("creating {}", package.join("data").display()))?;
    fs::create_dir_all(package.join("logs"))
        .with_context(|| format!("creating {}", package.join("logs").display()))?;

    let build = package.join("BUILD.txt");
    if build.is_file() {
        if let Ok(text) = read_text(&build) {
            if let Some(first) = text.lines().next() {
                println!("{first}");
            }
        }
    }
    if package.join("user.env").is_file() {
        println!("user.env: {}", package.join("user.env").display());
    }
    println!("game: {}", plan.title.display());
    for line in &plan.comments {
        println!("{line}");
    }
    println!("log:  {}", log.display());

    // The command (and its stdout/stderr handles) lives only for the child's
    // run, so both files are closed before the merge and removal below.
    let status = {
        let stdout = File::create(&log).with_context(|| format!("creating {}", log.display()))?;
        let stderr =
            File::create(&err_log).with_context(|| format!("creating {}", err_log.display()))?;
        let mut cmd = Command::new(&exe);
        cmd.args(&plan.args)
            .current_dir(&package)
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr));
        for name in &plan.clear {
            cmd.env_remove(name);
        }
        for op in &plan.env {
            match op {
                EnvOp::Set(name, value) => {
                    cmd.env(name, value);
                }
                EnvOp::Remove(name) => {
                    cmd.env_remove(name);
                }
            }
        }
        cmd.status()
            .with_context(|| format!("starting {}", exe.display()))?
    };

    // The error stream joins the log once the child is done (as launch.ps1).
    if let Ok(mut err) = File::open(&err_log) {
        if let Ok(mut out) = OpenOptions::new().append(true).open(&log) {
            let _ = io::copy(&mut err, &mut out);
        }
    }
    let _ = fs::remove_file(&err_log);
    let code = status.code().unwrap_or(1);
    println!("exit {code}");
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_default_and_override_and_warn() {
        let d = parse_options("").unwrap();
        assert_eq!(d.frame_rate, "auto");
        assert_eq!(d.stream_budget, "auto");
        assert_eq!(d.fsr_fg_version, "default");
        let a = parse_options("frame_rate = auto\nstream_budget = auto\n").unwrap();
        assert_eq!(a.frame_rate, "auto");
        assert_eq!(a.stream_budget, "auto");
        let o = parse_options(concat!(
            "\u{feff}; comment\n",
            "frame_rate = 40 # inline\n",
            "stream_budget = 6236\n",
            "fsr_fg_version = 3.1\n",
            "wave_lanes = 32\n",
        ))
        .unwrap();
        assert_eq!(o.frame_rate, "40");
        assert_eq!(o.stream_budget, "6236");
        assert_eq!(o.fsr_fg_version, "3.1");
        assert_eq!(o.warnings.len(), 1);
        assert!(parse_options("frame_rate = 45").is_err());
        assert!(parse_options("stream_budget = 012").is_err());
        assert!(parse_options("stream_budget = 12345678").is_err());
        assert!(parse_options("fsr_fg_version = 3.1.2.4").is_err());
        assert!(parse_options("fsr_fg_version = 3..1").is_err());
    }

    #[test]
    fn user_env_reads_quotes_empties_and_comments() {
        let (entries, warnings) = parse_user_env(concat!(
            "# note\n; note\n",
            "LARP_PIPELINE_WAIT_MS=8\n",
            "LARP_FOO = \"bar baz\"\n",
            "LARP_EMPTY=\n",
            "LARP_Q='q'\n",
            "not a line\n1BAD=x\n",
        ));
        assert_eq!(
            entries,
            vec![
                EnvOp::Set("LARP_PIPELINE_WAIT_MS".into(), "8".into()),
                EnvOp::Set("LARP_FOO".into(), "bar baz".into()),
                EnvOp::Remove("LARP_EMPTY".into()),
                EnvOp::Set("LARP_Q".into(), "q".into()),
            ]
        );
        assert_eq!(warnings.len(), 2);
    }

    #[test]
    fn decode_text_reads_utf8_utf16_and_ansi_without_failing() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFLARP_A=1\r\n"), "LARP_A=1\r\n");
        assert_eq!(decode_text(b"\xFF\xFEL\x00A\x00=\x001\x00"), "LA=1");
        assert_eq!(decode_text(b"\xFE\xFF\x00L\x00A\x00=\x001"), "LA=1");
        let ansi = decode_text(b"# caf\xE9\nLARP_A=1\n");
        assert!(ansi.starts_with("# caf"), "{ansi:?}");
        assert!(ansi.contains("\nLARP_A=1\n"), "{ansi:?}");
    }

    #[test]
    fn plan_builds_the_same_arguments_and_environment_as_launch_ps1() {
        let dir = std::env::temp_dir().join(format!("larp-launch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::create_dir_all(dir.join("data")).unwrap();
        let game = dir.join("game");
        fs::create_dir_all(&game).unwrap();
        File::create(game.join("game_scarlett_master.exe")).unwrap();
        fs::write(dir.join("game-dir.txt"), format!("{}\n", game.display())).unwrap();
        fs::write(
            dir.join("options.ini"),
            "frame_rate = 30\nstream_budget = 6236\nfsr_fg_version = 3.1\n",
        )
        .unwrap();
        fs::write(
            dir.join("user.env"),
            "LARP_PIPELINE_WAIT_MS=8\nLARP_PROMPTS=xbox\nLARP_TRAINER=\n",
        )
        .unwrap();
        let inherited = vec![
            (OsString::from("LARP_STALE"), OsString::from("1")),
            (OsString::from("PATH"), OsString::from("x")),
        ];
        let p = plan(&dir, true, false, &inherited).unwrap();
        let title = std::path::absolute(game.join("game_scarlett_master.exe")).unwrap();
        assert_eq!(
            p.args,
            vec![
                "run",
                title.to_string_lossy().as_ref(),
                "--execute",
                "--console",
                "series-s",
                "--stream-budget",
                "6236",
                "--",
                "-skipToIIS",
            ]
        );
        // Inherited LARP_* are removed, not just overridden.
        assert_eq!(p.clear, vec!["LARP_STALE".to_string()]);
        assert_eq!(p.effective("LARP_STALE"), None);
        // Base settings, then user.env in file order: the empty LARP_TRAINER
        // takes the default away, and LARP_PROMPTS=xbox overrides the base.
        assert_eq!(p.effective("LARP_TRAINER"), None);
        assert_eq!(p.effective("LARP_PROMPTS"), Some("xbox"));
        assert_eq!(p.effective("LARP_FRAME_RATE"), Some("30"));
        assert_eq!(p.effective("LARP_FSR_FG_VERSION"), Some("3.1"));
        assert_eq!(p.effective("LARP_PIPELINE_WAIT_MS"), Some("8"));
        assert_eq!(
            p.effective("LARP_CACHE_DIR"),
            Some(dir.join("cache").display().to_string().as_str())
        );
        assert_eq!(
            p.effective("LARP_DLSS_PATH"),
            Some(dir.join("bin").join("dlss").display().to_string().as_str())
        );
        // Series X with intro: no --console, no -skipToIIS.
        let x = plan(&dir, false, true, &[]).unwrap();
        assert!(!x.args.iter().any(|a| a == "--console" || a == "-skipToIIS"));
        // Default package: above bin\ when running from bin\.
        assert_eq!(
            default_package(
                &dir.join("bin").join("larp.exe"),
                Path::new("C:\\elsewhere")
            ),
            dir
        );
        assert_eq!(
            default_package(&dir.join("larp.exe"), Path::new("C:\\elsewhere")),
            PathBuf::from("C:\\elsewhere")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_plan_is_neutral_until_options_or_user_env_choose() {
        let dir = std::env::temp_dir().join(format!("larp-launch-defaults-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::create_dir_all(dir.join("data")).unwrap();
        let game = dir.join("game");
        fs::create_dir_all(&game).unwrap();
        File::create(game.join("game_scarlett_master.exe")).unwrap();
        fs::write(dir.join("game-dir.txt"), format!("{}\n", game.display())).unwrap();
        // No options.ini: no GPU profile is assumed (auto frame rate and budget).
        let p = plan(&dir, false, false, &[]).unwrap();
        let args = p.args.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(!args.iter().any(|a| *a == "--stream-budget"), "{args:?}");
        assert_eq!(p.effective("LARP_FRAME_RATE"), None);
        for (name, value) in [
            ("LARP_PIPELINE_WAIT_MS", "8"),
            ("LARP_HITCH_MS", "50"),
            ("LARP_CONTROLS", "pad"),
            ("LARP_PROMPTS", "xbox"),
            ("LARP_DS_TRIGGERS", "1"),
            ("LARP_TRAINER", "1"),
        ] {
            assert_eq!(p.effective(name), Some(value), "{name}");
        }
        // Crash/stall diagnostics stay opt-in (engine defaults: DRED off, stall 20 s).
        assert_eq!(p.effective("LARP_D3D12_DRED"), None);
        assert_eq!(p.effective("LARP_STALL_S"), None);
        // Series S adds --console series-s only.
        let s = plan(&dir, true, false, &[]).unwrap();
        let sargs = s.args.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(sargs.windows(2).any(|w| w == ["--console", "series-s"]), "{sargs:?}");
        assert!(!sargs.iter().any(|a| *a == "--stream-budget"), "{sargs:?}");
        // options.ini explicit profile values behave as before.
        fs::write(dir.join("options.ini"), "frame_rate = 60\nstream_budget = 6236\n").unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        let args = p.args.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(args.windows(2).any(|w| w == ["--stream-budget", "6236"]), "{args:?}");
        assert_eq!(p.effective("LARP_FRAME_RATE"), Some("60"));
        // options.ini overrides the budget; "default"/"auto" pass no --stream-budget,
        // letting the engine use its own/automatic sizing.
        fs::write(dir.join("options.ini"), "stream_budget = 3977\n").unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        let args = p.args.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(args.windows(2).any(|w| w == ["--stream-budget", "3977"]), "{args:?}");
        fs::write(dir.join("options.ini"), "frame_rate = auto\nstream_budget = auto\n").unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        assert!(!p.args.iter().any(|a| a == "--stream-budget"), "{:?}", p.args);
        assert_eq!(p.effective("LARP_FRAME_RATE"), None);
        fs::write(dir.join("options.ini"), "stream_budget = default\n").unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        assert!(!p.args.iter().any(|a| a == "--stream-budget"), "{:?}", p.args);
        fs::remove_file(dir.join("options.ini")).unwrap();
        // user.env still overrides the defaults.
        fs::write(
            dir.join("user.env"),
            "LARP_PIPELINE_WAIT_MS=50\nLARP_PROMPTS=auto\nLARP_CONTROLS=\n",
        )
        .unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        assert_eq!(p.effective("LARP_PIPELINE_WAIT_MS"), Some("50"));
        assert_eq!(p.effective("LARP_PROMPTS"), Some("auto"));
        assert_eq!(p.effective("LARP_CONTROLS"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn user_env_entries_apply_in_file_order_against_the_defaults() {
        let dir = std::env::temp_dir().join(format!("larp-launch-order-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let game = dir.join("game");
        fs::create_dir_all(&game).unwrap();
        File::create(game.join("game_scarlett_master.exe")).unwrap();
        fs::write(dir.join("game-dir.txt"), format!("{}\n", game.display())).unwrap();
        fs::write(
            dir.join("user.env"),
            "LARP_PROMPTS=\nLARP_X=1\nLARP_X=\nLARP_Y=\nLARP_Y=2\n",
        )
        .unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        assert_eq!(p.effective("LARP_PROMPTS"), None);
        assert_eq!(p.effective("LARP_X"), None);
        assert_eq!(p.effective("LARP_Y"), Some("2"));
        // Non-UTF-8 bytes in user.env do not stop the launch.
        fs::write(dir.join("user.env"), b"# caf\xE9\nLARP_Z=3\n").unwrap();
        let p = plan(&dir, false, false, &[]).unwrap();
        assert_eq!(p.effective("LARP_Z"), Some("3"));
        let _ = fs::remove_dir_all(&dir);
    }
}
