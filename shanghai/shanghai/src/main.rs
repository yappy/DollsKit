//! Rust 版管理人形。
//!
//! 設定ファイルの説明は [sys::config::Config] にある。

// ドキュメントはライブラリの外部仕様の説明のためではなく、
// private も含めた実装の解説のために生成する。
#![allow(rustdoc::private_intra_doc_links)]

use anyhow::{bail, Context, Result};
use customlog::{ConsoleLogger, FileLogger, FlushGuard, RotateOptions, RotateSize};
use getopts::Options;
use log::{LevelFilter, error, info};
use std::env;
use std::io::{self, Write};
use sys::sysmod::SystemModules;
use sys::taskserver::{Control, RunResult, TaskServer};

/// ログのファイル出力先。
const FILE_LOG: &str = "shanghai.log";
const LOG_FILTER: &[&str] = &[module_path!(), "sys"];
const LOG_ROTATE_SIZE: usize = 1024 * 1024;
const LOG_ROTATE_COUNT: u16 = 10;
const LOG_BUF_SIZE: usize = 64 * 1024;

const XDG_ENV_VARS: &[&str] = &["XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME"];

fn log_target_filter(target: &str) -> bool {
    LOG_FILTER.iter().any(|filter| target.starts_with(filter))
}

/// ロギングシステムを有効化する。
///
/// 出力先は stdout と ファイル。
/// ログレベルは Error, Warn, Info, Debug, Trace の5段階である。
/// フィルタは Info 以上、
/// ただし verbose モードの場合は stdout へは Trace 以上のログが出力される。
/// (debug build では自動的に)
///
/// * `opts` - 起動オプション。
fn init_log(verbose: bool) -> Result<FlushGuard> {
    // filter = Off, Error, Warn, Info, Debug, Trace
    let rotate_opts = RotateOptions {
        size: RotateSize::Enabled(LOG_ROTATE_SIZE),
        file_count: LOG_ROTATE_COUNT,
        ..Default::default()
    };

    let log_dir = utils::dir::cache_dir()?;
    let file_path = log_dir.join(FILE_LOG);
    let file_log = FileLogger::new_boxed(
        LevelFilter::Info,
        log_target_filter,
        customlog::default_formatter,
        &file_path,
        LOG_BUF_SIZE,
        rotate_opts,
    )?;
    let file_path = file_path.canonicalize()?;

    // -v または debug build なら最大出力にする
    let console_filter = if cfg!(debug_assertions) || verbose {
        LevelFilter::Trace
    } else {
        LevelFilter::Info
    };
    let console_log = ConsoleLogger::new_boxed(
        customlog::Console::Stdout,
        console_filter,
        log_target_filter,
        customlog::default_formatter,
    );
    let loggers = vec![console_log, file_log];

    let guard = customlog::init(loggers, LevelFilter::Trace);
    info!("init log: {}", file_path.to_string_lossy());

    Ok(guard)
}

/// 起動時に一度だけブートメッセージを通知するタスク。
async fn boot_msg_task(ctrl: Control) -> Result<()> {
    let build_info = verinfo::version_info();
    let now = chrono::Local::now();
    let now = now.format("%F %T %:z");
    let msg = format!("[{now}] Boot...\n{build_info}");

    {
        let mut discord = ctrl.sysmods().discord.lock().await;
        if let Err(why) = discord.say(&msg).await {
            error!("error on discord notification");
            error!("{why:#?}");
        }
    }

    Ok(())
}

/// システムメイン処理。
/// コマンドラインとデーモン化、ログの初期化の後に入る。
///
/// 設定データをロードする。
/// その後、システムモジュールとタスクサーバを初期化し、システムの実行を開始する。
///
/// * SIGUSR1: ログのフラッシュ
/// * SIGUSR2: なし
fn system_main() -> Result<()> {
    let config_dir = utils::dir::config_dir()?;

    let sigusr1 = || {
        info!("Flush log");
        log::logger().flush();
        None
    };
    let sigusr2 = || None;

    loop {
        info!("system main");
        info!("{}", verinfo::version_info());
        log::logger().flush();

        sys::config::load(&config_dir)?;

        let sysmods = SystemModules::new()?;
        let ts = TaskServer::new(sysmods);

        ts.spawn_oneshot_task("boot_msg", boot_msg_task);
        let run_result = ts.run(sigusr1, sigusr2);

        info!("task server dropped");

        match run_result {
            RunResult::Shutdown => {
                info!("result: shutdown");
                break;
            }
            RunResult::Reboot => {
                info!("result: reboot");
            }
        }
    }

    Ok(())
}

fn append_systemd_environment(unit: &mut String, name: &str, value: &str) {
    unit.push_str("Environment=\"");
    unit.push_str(name);
    unit.push('=');
    for ch in value.chars() {
        match ch {
            '"' => unit.push_str("\\\""),
            '\\' => unit.push_str("\\\\"),
            '%' => unit.push_str("%%"), // systemd の指定子展開を防ぐ
            ch if ch.is_control() => unit.push_str(&format!("\\u{:04x}", u32::from(ch))),
            ch => unit.push(ch),
        }
    }
    unit.push_str("\"\n");
}

fn quote_systemd_path(path: &str, escape_dollar: bool) -> Result<String> {
    let mut quoted = String::from("\"");
    for ch in path.chars() {
        if ch.is_control() {
            bail!("Control character in systemd path");
        }
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '%' => quoted.push_str("%%"),
            '$' if escape_dollar => quoted.push_str("$$"),
            ch => quoted.push(ch),
        }
    }
    quoted.push('"');
    Ok(quoted)
}

fn format_systemd_directory(path: &str) -> Result<String> {
    // WorkingDirectory= treats quotes as literal path characters.
    let mut formatted = String::with_capacity(path.len());
    for ch in path.chars() {
        if ch.is_control() {
            bail!("Control character in systemd path");
        }
        match ch {
            '%' => formatted.push_str("%%"),
            ch => formatted.push(ch),
        }
    }
    Ok(formatted)
}

fn print_systemd_user_unit() -> Result<()> {
    let exe = env::current_exe()?;
    let exe = exe.to_str().context("Invalid UTF-8")?;
    let exe = quote_systemd_path(exe, true)?;
    let cd = env::current_dir()?;
    let cd = cd.to_str().context("Invalid UTF-8")?;
    let cd = format_systemd_directory(cd)?;
    let home = utils::dir::home_dir()?;
    let home = home.to_str().context("Invalid UTF-8")?;

    const TIMEOUT_STOP_SEC: u32 = 20;

    let mut environment = String::new();
    append_systemd_environment(&mut environment, "HOME", home);
    for &name in XDG_ENV_VARS {
        if let Some(value) = env::var_os(name) {
            let value = value
                .to_str()
                .with_context(|| format!("Invalid UTF-8 in {name}"))?;
            append_systemd_environment(&mut environment, name, value);
        }
    }

    let src = format!(
        "\
# Auto generated by shanghai
# Install under $XDG_CONFIG_HOME/systemd/user/ or ~/.config/systemd/user/
# `systemctl --user daemon-reload`
# `systemctl --user enable --now shanghai.service`
# To start at boot without a login session, run `sudo loginctl enable-linger <user>` once.

[Unit]
Description=House Management System

[Service]
Type=simple
Restart=always
{environment}WorkingDirectory={cd}
ExecStart={exe}
# ExecStop default: SYGTERM
TimeoutStopSec={TIMEOUT_STOP_SEC}
ExecReload=/bin/kill -s SIGUSR1 $MAINPID

[Install]
WantedBy=default.target
"
    );

    let mut stdout = io::stdout().lock();
    stdout.write_all(src.as_bytes())?;
    stdout.flush()?;
    Ok(())
}

/// コマンドラインのヘルプを表示する。
///
/// * `program` - プログラム名 (argv\[0\])。
/// * `opts` - パーサオブジェクト。
fn print_help(program: &str, opts: Options) {
    let brief = format!("Usage: {program} [options]");
    print!("{}", opts.usage(&brief));
}

/// エントリポイント。
///
/// コマンドラインで指定された出力を行うか、ログを初期化して [system_main] を呼ぶ。
pub fn main() -> Result<()> {
    // コマンドライン引数のパース
    let args: Vec<String> = env::args().collect();
    let program = &args[0];

    let mut opts = Options::new();
    opts.optflag("h", "help", "Print this help");
    opts.optflag("v", "verbose", "Print verbose logs on stdout");
    opts.optflag(
        "",
        "print-systemd-unit",
        "Print the systemd user unit and exit",
    );
    let matches = match opts.parse(&args[1..]) {
        Ok(m) => m,
        Err(fail) => {
            eprintln!("{fail}");
            std::process::exit(1);
        }
    };

    // --help がある場合は出力して終了
    if matches.opt_present("h") {
        print_help(program, opts);
        std::process::exit(0);
    }

    if matches.opt_present("print-systemd-unit") {
        return print_systemd_user_unit();
    }

    let _flush = init_log(matches.opt_present("v"))?;

    system_main().map_err(|e| {
        error!("Error in system_main");
        error!("{e:#}");
        e
    })

    // drop(_flush)
}
